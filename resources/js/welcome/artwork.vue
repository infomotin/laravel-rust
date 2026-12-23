<script setup lang="ts">
import { defineComponent, h, useId } from 'vue';

type Point = [number, number];

/** The dark sand grays from Laravel's palette, darkest first. */
const GRAYS = [
    '#111110',
    '#191918',
    '#222221',
    '#2a2a28',
    '#31312e',
    '#3b3a37',
    '#494844',
    '#62605b',
    '#6f6d66',
    '#7c7b74',
    '#b5b3ad',
    '#eeeeec',
] as const;

const WIDTH = 400;
const HEIGHT = 216;

const OXYGEN = { top: GRAYS[11], front: GRAYS[10], side: GRAYS[8] };

const LATTICE = { left: 71, top: 72, step: 48, rowStep: 44, columns: 6, rows: 3 };

/** How far the lattice's back layer sits from its front: right and up. */
const LATTICE_DEPTH: Point = [18, -14];

/** How long the oxidation takes to spread one atom further from the top-left corner. */
const SPREAD_MS = 110;

interface Atom {
    isBack: boolean;
    column: number;
    row: number;
    x: number;
    y: number;
    wave: number;
}

const ATOMS: Atom[] = [true, false].flatMap((isBack) =>
    Array.from({ length: LATTICE.columns * LATTICE.rows }, (_, index) => {
        const column = index % LATTICE.columns;
        const row = Math.floor(index / LATTICE.columns);
        const [dx, dy] = isBack ? LATTICE_DEPTH : [0, 0];

        return {
            isBack,
            column,
            row,
            x: LATTICE.left + column * LATTICE.step + dx,
            y: LATTICE.top + row * LATTICE.rowStep + dy,
            wave: column + row + (isBack ? 1 : 0),
        };
    }),
);

interface Bond {
    from: Atom;
    to: Atom;
}

const BONDS: Bond[] = ATOMS.flatMap((atom) => {
    const neighbours = ATOMS.filter(
        (other) =>
            other.isBack === atom.isBack &&
            ((other.column === atom.column + 1 && other.row === atom.row) ||
                (other.row === atom.row + 1 && other.column === atom.column)),
    );
    const behind = atom.isBack
        ? []
        : ATOMS.filter((other) => other.isBack && other.column === atom.column && other.row === atom.row);

    return [...neighbours, ...behind].map((other) => ({ from: atom, to: other }));
});

interface OxygenAtom {
    column: number;
    x: number;
    y: number;
    from: Point;
    wave: number;
}

const OXYGEN_ATOMS: OxygenAtom[] = Array.from({ length: (LATTICE.columns - 1) * (LATTICE.rows - 1) }, (_, index) => {
    const column = index % (LATTICE.columns - 1);
    const row = Math.floor(index / (LATTICE.columns - 1));
    const x = LATTICE.left + (column + 0.5) * LATTICE.step;
    const y = LATTICE.top + (row + 0.5) * LATTICE.rowStep;

    return { column, x, y, from: [x < WIDTH / 2 ? -140 : 140, row === 0 ? -60 : 60] as Point, wave: column + row };
});

const CUBE_DEPTH: Point = [0.45, -0.35];

function cubeFaces(x: number, y: number, side: number) {
    const half = side / 2;
    const [dx, dy] = [CUBE_DEPTH[0] * side, CUBE_DEPTH[1] * side];
    const left = x - half;
    const right = x + half;
    const top = y - half;
    const bottom = y + half;
    const toPoints = (...corners: Point[]) => corners.map(([cx, cy]) => `${cx},${cy}`).join(' ');

    return {
        ridge: toPoints([left, top], [right, top], [right + dx, top + dy]),
        front: toPoints([left, top], [right, top], [right, bottom], [left, bottom]),
        top: toPoints([left, top], [left + dx, top + dy], [right + dx, top + dy], [right, top]),
        side: toPoints([right, top], [right + dx, top + dy], [right + dx, bottom + dy], [right, bottom]),
    };
}

const Cube = defineComponent({
    props: {
        x: { type: Number, required: true },
        y: { type: Number, required: true },
        side: { type: Number, required: true },
        fills: { type: Object as () => { top: string; front: string; side: string }, required: true },
        highlight: String,
    },
    setup(props) {
        return () => {
            const faces = cubeFaces(props.x, props.y, props.side);
            const children = [
                h('polygon', { points: faces.side, fill: props.fills.side }),
                h('polygon', { points: faces.top, fill: props.fills.top }),
                h('polygon', { points: faces.front, fill: props.fills.front }),
            ];

            if (props.highlight) {
                children.push(
                    h('polyline', {
                        points: faces.ridge,
                        fill: 'none',
                        stroke: props.highlight,
                        'stroke-opacity': '0.5',
                        'stroke-width': '0.75',
                        'stroke-linejoin': 'round',
                        'stroke-linecap': 'round',
                    }) as never,
                );
            }

            return children;
        };
    },
});

const Grain = defineComponent({
    props: {
        id: { type: String, required: true },
        amount: { type: Number, default: 0.6 },
    },
    setup(props) {
        return () =>
            h(
                'filter',
                {
                    id: props.id,
                    x: '0',
                    y: '0',
                    width: '100%',
                    height: '100%',
                    'color-interpolation-filters': 'sRGB',
                },
                [
                    h('feTurbulence', {
                        type: 'fractalNoise',
                        'base-frequency': '0.9',
                        'num-octaves': '2',
                        'stitch-tiles': 'stitch',
                        result: 'turbulence',
                    }),
                    h('feColorMatrix', {
                        in: 'turbulence',
                        type: 'matrix',
                        values: '0.33 0.33 0.33 0 0  0.33 0.33 0.33 0 0  0.33 0.33 0.33 0 0  0 0 0 0 1',
                        result: 'noise',
                    }),
                    h('feComposite', {
                        in: 'SourceGraphic',
                        in2: 'noise',
                        operator: 'arithmetic',
                        k1: '0',
                        k2: '1',
                        k3: props.amount,
                        k4: -props.amount / 2,
                        result: 'speckled',
                    }),
                    h('feComposite', { in: 'speckled', in2: 'SourceGraphic', operator: 'in' }),
                ],
            );
    },
});

const CardNoise = defineComponent({
    props: {
        id: { type: String, required: true },
    },
    setup(props) {
        return () =>
            h(
                'svg',
                {
                    xmlns: 'http://www.w3.org/2000/svg',
                    'aria-hidden': 'true',
                    class: 'pointer-events-none absolute inset-0 z-10 overflow-hidden mix-blend-overlay',
                    width: '100%',
                    height: '100%',
                    preserveAspectRatio: 'none',
                    style: 'opacity: 0.75',
                },
                [
                    h('defs', [
                        h('filter', { id: props.id }, [
                            h('feTurbulence', {
                                type: 'turbulence',
                                baseFrequency: '1',
                                numOctaves: '1',
                                stitchTiles: 'stitch',
                            }),
                            h('feColorMatrix', {
                                type: 'matrix',
                                values: '0 0 0 0 0  0 0 0 0 0  0 0 0 0 0  0 0 0 0.8 0',
                            }),
                        ]),
                    ]),
                    h('rect', { width: '100%', height: '100%', filter: `url(#${props.id})` }),
                ],
            );
    },
});

const id = useId();
const grain = `${id}-face-grain`;
const noise = `${id}-noise`;
</script>

<template>
    <div class="absolute inset-0 bg-[#232321]">
        <div class="pointer-events-none absolute inset-0 bg-[radial-gradient(ellipse_at_52%_46%,rgba(255,255,248,0.08)_0%,rgba(0,0,0,0.28)_100%)]" />
        <CardNoise :id="noise" />
        <svg
            aria-hidden
            :viewBox="`0 0 ${WIDTH} ${HEIGHT}`"
            preserve-aspect-ratio="xMidYMid meet"
            class="absolute inset-0 size-full overflow-visible"
        >
            <defs>
                <Grain :id="grain" :amount="0.6" />
                <linearGradient :id="`${id}-iron`" x1="0" y1="0" x2="1" y2="1">
                    <stop offset="0" :stop-color="GRAYS[8]" />
                    <stop offset="1" :stop-color="GRAYS[4]" />
                </linearGradient>
                <linearGradient :id="`${id}-oxide`" x1="0" y1="0" x2="1" y2="1">
                    <stop offset="0" :stop-color="GRAYS[4]" />
                    <stop offset="1" :stop-color="GRAYS[1]" />
                </linearGradient>
            </defs>
            <g>
                <template v-for="({ from, to }, index) in BONDS" :key="index">
                    <line
                        :x1="from.x"
                        :y1="from.y"
                        :x2="to.x"
                        :y2="to.y"
                        :stroke="from.isBack ? GRAYS[4] : GRAYS[6]"
                        stroke-width="1.25"
                    />
                </template>
                <template v-for="({ isBack, x, y, wave }, index) in ATOMS" :key="index">
                    <g :opacity="isBack ? 0.55 : 1">
                        <g :filter="`url(#${grain})`">
                            <Cube
                                :x="x"
                                :y="y"
                                :side="isBack ? 14 : 18"
                                :fills="{ top: GRAYS[9], front: `url(#${id}-iron)`, side: GRAYS[2] }"
                                :highlight="GRAYS[11]"
                            />
                        </g>
                        <g
                            :style="{ transitionDelay: `${wave * SPREAD_MS + 250}ms` }"
                            class="origin-center scale-90 opacity-0 transition-[opacity,scale] duration-500 ease-out [transform-box:fill-box] group-hover:scale-110 group-hover:opacity-100 motion-reduce:transition-none"
                        >
                            <Cube
                                :x="x"
                                :y="y"
                                :side="isBack ? 14 : 18"
                                :fills="{ top: GRAYS[5], front: `url(#${id}-oxide)`, side: GRAYS[0] }"
                            />
                        </g>
                    </g>
                </template>
                <template v-for="({ x, y, from, wave }, index) in OXYGEN_ATOMS" :key="index">
                    <g
                        :style="{
                            '--from-x': `${from[0]}px`,
                            '--from-y': `${from[1]}px`,
                            transitionDelay: `${wave * SPREAD_MS}ms`,
                        }"
                        class="translate-x-(--from-x) translate-y-(--from-y) opacity-0 transition-[translate,opacity] duration-500 ease-out group-hover:translate-x-0 group-hover:translate-y-0 group-hover:opacity-100 motion-reduce:transition-none"
                    >
                        <Cube :x="x" :y="y" :side="7" :fills="OXYGEN" />
                    </g>
                </template>
            </g>
        </svg>
    </div>
</template>
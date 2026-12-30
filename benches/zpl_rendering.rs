//! Benchmarks for ZPL parsing and rendering performance.

use criterion::{BenchmarkId, Criterion, criterion_group, criterion_main};
use rust_zpl::{
    drawers::{Drawer, DrawerOptions},
    parser::Parser,
};
use std::hint::black_box;

const SIMPLE_ZPL: &[u8] = b"^XA^FO50,50^FDHello^FS^XZ";
const COMPLEX_ZPL: &[u8] = b"^XA\
    ^FO50,50^FDHello World!^FS\
    ^FO50,100^FDZPL to PNG Converter^FS\
    ^FO50,150^GB200,100,5^FS\
    ^FO300,150^FDBox Demo^FS\
    ^FO50,300^A0,30^FDLarge Text^FS\
    ^FO50,350^A0,20^FDMedium Text^FS\
    ^FO50,400^GB300,50,3^FS\
    ^FO400,400^GB50,50,2^FS\
    ^XZ";

fn benchmark_parsing(c: &mut Criterion) {
    let mut group = c.benchmark_group("parsing");

    group.bench_function("simple_zpl", |b| {
        let mut parser = Parser::new();
        b.iter(|| {
            let labels = parser.parse(black_box(SIMPLE_ZPL)).unwrap();
            black_box(labels);
        });
    });

    group.bench_function("complex_zpl", |b| {
        let mut parser = Parser::new();
        b.iter(|| {
            let labels = parser.parse(black_box(COMPLEX_ZPL)).unwrap();
            black_box(labels);
        });
    });

    group.finish();
}

fn benchmark_rendering(c: &mut Criterion) {
    let mut group = c.benchmark_group("rendering");

    let options = DrawerOptions {
        label_width_mm: 101.6,
        label_height_mm: 152.4,
        dpmm: 8,
    };
    let drawer = Drawer::with_options(options);
    let mut parser = Parser::new();

    // Pre-parse labels
    let simple_label = parser
        .parse(SIMPLE_ZPL)
        .unwrap()
        .into_iter()
        .next()
        .unwrap();
    let complex_label = parser
        .parse(COMPLEX_ZPL)
        .unwrap()
        .into_iter()
        .next()
        .unwrap();

    group.bench_function("simple_label", |b| {
        b.iter(|| {
            let img = drawer.draw_label(black_box(&simple_label)).unwrap();
            black_box(img);
        });
    });

    group.bench_function("complex_label", |b| {
        b.iter(|| {
            let img = drawer.draw_label(black_box(&complex_label)).unwrap();
            black_box(img);
        });
    });

    group.finish();
}

fn benchmark_end_to_end(c: &mut Criterion) {
    let mut group = c.benchmark_group("end_to_end");

    let options = DrawerOptions {
        label_width_mm: 101.6,
        label_height_mm: 152.4,
        dpmm: 8,
    };

    group.bench_function("simple_zpl_to_png", |b| {
        b.iter(|| {
            let mut parser = Parser::new();
            let drawer = Drawer::with_options(options);
            let labels = parser.parse(black_box(SIMPLE_ZPL)).unwrap();
            let img = drawer.draw_label(&labels[0]).unwrap();
            black_box(img);
        });
    });

    group.bench_function("complex_zpl_to_png", |b| {
        b.iter(|| {
            let mut parser = Parser::new();
            let drawer = Drawer::with_options(options);
            let labels = parser.parse(black_box(COMPLEX_ZPL)).unwrap();
            let img = drawer.draw_label(&labels[0]).unwrap();
            black_box(img);
        });
    });

    group.finish();
}

fn benchmark_resolution_scaling(c: &mut Criterion) {
    let mut group = c.benchmark_group("resolution_scaling");
    let mut parser = Parser::new();
    let label = parser
        .parse(COMPLEX_ZPL)
        .unwrap()
        .into_iter()
        .next()
        .unwrap();

    for dpmm in [4, 6, 8, 12, 16].iter() {
        let options = DrawerOptions {
            label_width_mm: 101.6,
            label_height_mm: 152.4,
            dpmm: *dpmm,
        };
        let drawer = Drawer::with_options(options);

        group.bench_with_input(BenchmarkId::from_parameter(dpmm), dpmm, |b, _| {
            b.iter(|| {
                let img = drawer.draw_label(black_box(&label)).unwrap();
                black_box(img);
            });
        });
    }

    group.finish();
}

criterion_group!(
    benches,
    benchmark_parsing,
    benchmark_rendering,
    benchmark_end_to_end,
    benchmark_resolution_scaling
);
criterion_main!(benches);

//! Precomputed extended palettes of the built-in themes.
//!
//! Upstream iced computes these lazily at runtime with `std::sync::LazyLock`,
//! which is not available on targets without atomic compare-and-swap (like the
//! ESP32-C2). Precomputing them also saves a lot of soft-float math at startup
//! and keeps the palettes in flash instead of RAM.
//!
//! DO NOT EDIT: this file is checked by the `generated_palettes_are_up_to_date`
//! test. Regenerate it with:
//!
//! ```sh
//! ICED_REGENERATE_PALETTES=1 cargo test -p iced_core --features std generated_palettes
//! ```
use super::{
    Background, Danger, Extended, Pair, Primary, Secondary, Success, Warning,
};
use crate::Color;

pub(super) const LIGHT: Extended = Extended {
    background: Background {
        base: Pair {
            color: Color {
                r: 1.0,
                g: 1.0,
                b: 1.0,
                a: 1.0,
            },
            text: Color {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 1.0,
            },
        },
        weakest: Pair {
            color: Color {
                r: 0.96058697,
                g: 0.96058697,
                b: 0.96058685,
                a: 1.0,
            },
            text: Color {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 1.0,
            },
        },
        weaker: Pair {
            color: Color {
                r: 0.90850985,
                g: 0.90850985,
                b: 0.9085096,
                a: 1.0,
            },
            text: Color {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.8698165,
                g: 0.8698165,
                b: 0.8698163,
                a: 1.0,
            },
            text: Color {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 1.0,
            },
        },
        neutral: Pair {
            color: Color {
                r: 0.8378171,
                g: 0.83781713,
                b: 0.8378169,
                a: 1.0,
            },
            text: Color {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.8060454,
                g: 0.80604553,
                b: 0.8060454,
                a: 1.0,
            },
            text: Color {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 1.0,
            },
        },
        stronger: Pair {
            color: Color {
                r: 0.7745067,
                g: 0.7745066,
                b: 0.7745065,
                a: 1.0,
            },
            text: Color {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 1.0,
            },
        },
        strongest: Pair {
            color: Color {
                r: 0.7432059,
                g: 0.7432059,
                b: 0.7432057,
                a: 1.0,
            },
            text: Color {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 1.0,
            },
        },
    },
    primary: Primary {
        base: Pair {
            color: Color {
                r: 0.34509805,
                g: 0.39607844,
                b: 0.9490196,
                a: 1.0,
            },
            text: Color {
                r: 0.9798983,
                g: 0.9806327,
                b: 0.99753255,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.7073678,
                g: 0.72073203,
                b: 0.96983844,
                a: 1.0,
            },
            text: Color {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.4210053,
                g: 0.4602145,
                b: 0.99999994,
                a: 1.0,
            },
            text: Color {
                r: 0.08162055,
                g: 0.09287415,
                b: 0.2478005,
                a: 1.0,
            },
        },
    },
    secondary: Secondary {
        base: Pair {
            color: Color {
                r: 0.5901757,
                g: 0.5901757,
                b: 0.5901755,
                a: 1.0,
            },
            text: Color {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.69251275,
                g: 0.69251275,
                b: 0.6925126,
                a: 1.0,
            },
            text: Color {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.4909941,
                g: 0.49099422,
                b: 0.49099404,
                a: 1.0,
            },
            text: Color {
                r: 0.101708345,
                g: 0.101708375,
                b: 0.101708315,
                a: 1.0,
            },
        },
    },
    success: Success {
        base: Pair {
            color: Color {
                r: 0.07058824,
                g: 0.4,
                b: 0.30980393,
                a: 1.0,
            },
            text: Color {
                r: 0.97782844,
                g: 0.98069435,
                b: 0.97946006,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.66790056,
                g: 0.7218391,
                b: 0.69924384,
                a: 1.0,
            },
            text: Color {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.0,
                g: 0.5395266,
                b: 0.40477857,
                a: 1.0,
            },
            text: Color {
                r: 0.0,
                g: 0.11563789,
                b: 0.07696322,
                a: 1.0,
            },
        },
    },
    warning: Warning {
        base: Pair {
            color: Color {
                r: 0.7176471,
                g: 0.49411765,
                b: 0.2,
                a: 1.0,
            },
            text: Color {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.8456525,
                g: 0.7517053,
                b: 0.6798757,
                a: 1.0,
            },
            text: Color {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.6185203,
                g: 0.363225,
                b: 0.0,
                a: 1.0,
            },
            text: Color {
                r: 0.98536485,
                g: 0.9801454,
                b: 0.9776915,
                a: 1.0,
            },
        },
    },
    danger: Danger {
        base: Pair {
            color: Color {
                r: 0.7647059,
                g: 0.25882354,
                b: 0.24705882,
                a: 1.0,
            },
            text: Color {
                r: 0.98994833,
                g: 0.9789242,
                b: 0.97881633,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.86898863,
                g: 0.68914694,
                b: 0.6870905,
                a: 1.0,
            },
            text: Color {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.9983935,
                g: 0.25801495,
                b: 0.26613584,
                a: 1.0,
            },
            text: Color {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 1.0,
            },
        },
    },
    is_dark: false,
};

pub(super) const DARK: Extended = Extended {
    background: Background {
        base: Pair {
            color: Color {
                r: 0.16862746,
                g: 0.1764706,
                b: 0.19215687,
                a: 1.0,
            },
            text: Color {
                r: 0.9,
                g: 0.9,
                b: 0.9,
                a: 1.0,
            },
        },
        weakest: Pair {
            color: Color {
                r: 0.19646299,
                g: 0.2061117,
                b: 0.22542131,
                a: 1.0,
            },
            text: Color {
                r: 0.9,
                g: 0.9,
                b: 0.9,
                a: 1.0,
            },
        },
        weaker: Pair {
            color: Color {
                r: 0.23455015,
                g: 0.24669519,
                b: 0.2710171,
                a: 1.0,
            },
            text: Color {
                r: 0.9,
                g: 0.9,
                b: 0.9,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.26379564,
                g: 0.27787387,
                b: 0.30607915,
                a: 1.0,
            },
            text: Color {
                r: 0.9,
                g: 0.9,
                b: 0.9,
                a: 1.0,
            },
        },
        neutral: Pair {
            color: Color {
                r: 0.28858575,
                g: 0.30431166,
                b: 0.33582836,
                a: 1.0,
            },
            text: Color {
                r: 0.9,
                g: 0.9,
                b: 0.9,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.31373876,
                g: 0.33114386,
                b: 0.3660363,
                a: 1.0,
            },
            text: Color {
                r: 0.9,
                g: 0.9,
                b: 0.9,
                a: 1.0,
            },
        },
        stronger: Pair {
            color: Color {
                r: 0.3392394,
                g: 0.35835388,
                b: 0.39668313,
                a: 1.0,
            },
            text: Color {
                r: 0.99999994,
                g: 0.99999994,
                b: 0.99999994,
                a: 1.0,
            },
        },
        strongest: Pair {
            color: Color {
                r: 0.36507416,
                g: 0.38592654,
                b: 0.4277506,
                a: 1.0,
            },
            text: Color {
                r: 0.99999994,
                g: 0.99999994,
                b: 0.99999994,
                a: 1.0,
            },
        },
    },
    primary: Primary {
        base: Pair {
            color: Color {
                r: 0.34509805,
                g: 0.39607844,
                b: 0.9490196,
                a: 1.0,
            },
            text: Color {
                r: 0.9798983,
                g: 0.9806327,
                b: 0.99753255,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.28964368,
                g: 0.32927224,
                b: 0.76427686,
                a: 1.0,
            },
            text: Color {
                r: 0.99999994,
                g: 0.99999994,
                b: 0.99999994,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.4210053,
                g: 0.4602145,
                b: 0.99999994,
                a: 1.0,
            },
            text: Color {
                r: 0.08162055,
                g: 0.09287415,
                b: 0.2478005,
                a: 1.0,
            },
        },
    },
    secondary: Secondary {
        base: Pair {
            color: Color {
                r: 0.5323714,
                g: 0.5430339,
                b: 0.5657338,
                a: 1.0,
            },
            text: Color {
                r: 0.11358426,
                g: 0.116644524,
                b: 0.123159744,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.4875995,
                g: 0.4930762,
                b: 0.50479966,
                a: 1.0,
            },
            text: Color {
                r: 0.10073403,
                g: 0.10230594,
                b: 0.10567074,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.59120613,
                g: 0.6083742,
                b: 0.6445801,
                a: 1.0,
            },
            text: Color {
                r: 0.1304707,
                g: 0.13539815,
                b: 0.1457898,
                a: 1.0,
            },
        },
    },
    success: Success {
        base: Pair {
            color: Color {
                r: 0.07058824,
                g: 0.4,
                b: 0.30980393,
                a: 1.0,
            },
            text: Color {
                r: 0.99999994,
                g: 0.99999994,
                b: 0.99999994,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.119349174,
                g: 0.3322192,
                b: 0.2698727,
                a: 1.0,
            },
            text: Color {
                r: 0.9,
                g: 0.9,
                b: 0.9,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.0,
                g: 0.5395266,
                b: 0.40477857,
                a: 1.0,
            },
            text: Color {
                r: 0.0,
                g: 0.11563789,
                b: 0.07696322,
                a: 1.0,
            },
        },
    },
    warning: Warning {
        base: Pair {
            color: Color {
                r: 1.0,
                g: 0.75686276,
                b: 0.30588236,
                a: 1.0,
            },
            text: Color {
                r: 0.2478005,
                g: 0.17801657,
                b: 0.048578553,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.8034333,
                g: 0.6100995,
                b: 0.26710948,
                a: 1.0,
            },
            text: Color {
                r: 0.191383,
                g: 0.13589334,
                b: 0.037465807,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.8680491,
                g: 0.63088334,
                b: 0.1374281,
                a: 1.0,
            },
            text: Color {
                r: 0.20992869,
                g: 0.14185861,
                b: 0.010881056,
                a: 1.0,
            },
        },
    },
    danger: Danger {
        base: Pair {
            color: Color {
                r: 0.7647059,
                g: 0.25882354,
                b: 0.24705882,
                a: 1.0,
            },
            text: Color {
                r: 0.98994833,
                g: 0.9789242,
                b: 0.97881633,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.6156317,
                g: 0.22986543,
                b: 0.22688806,
                a: 1.0,
            },
            text: Color {
                r: 0.99999994,
                g: 0.99999994,
                b: 0.99999994,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.9983935,
                g: 0.25801495,
                b: 0.26613584,
                a: 1.0,
            },
            text: Color {
                r: 0.24733943,
                g: 0.034977023,
                b: 0.037194587,
                a: 1.0,
            },
        },
    },
    is_dark: true,
};

pub(super) const DRACULA: Extended = Extended {
    background: Background {
        base: Pair {
            color: Color {
                r: 0.15686275,
                g: 0.16470589,
                b: 0.21176471,
                a: 1.0,
            },
            text: Color {
                r: 0.972549,
                g: 0.972549,
                b: 0.9490196,
                a: 1.0,
            },
        },
        weakest: Pair {
            color: Color {
                r: 0.1836648,
                g: 0.19319928,
                b: 0.25146157,
                a: 1.0,
            },
            text: Color {
                r: 0.972549,
                g: 0.972549,
                b: 0.9490196,
                a: 1.0,
            },
        },
        weaker: Pair {
            color: Color {
                r: 0.22036624,
                g: 0.23219669,
                b: 0.30598244,
                a: 1.0,
            },
            text: Color {
                r: 0.972549,
                g: 0.972549,
                b: 0.9490196,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.2485655,
                g: 0.2621486,
                b: 0.34797704,
                a: 1.0,
            },
            text: Color {
                r: 0.972549,
                g: 0.972549,
                b: 0.9490196,
                a: 1.0,
            },
        },
        neutral: Pair {
            color: Color {
                r: 0.2724779,
                g: 0.2875423,
                b: 0.38364765,
                a: 1.0,
            },
            text: Color {
                r: 0.972549,
                g: 0.972549,
                b: 0.9490196,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.29674807,
                g: 0.31331164,
                b: 0.41990057,
                a: 1.0,
            },
            text: Color {
                r: 0.972549,
                g: 0.972549,
                b: 0.9490196,
                a: 1.0,
            },
        },
        stronger: Pair {
            color: Color {
                r: 0.3213608,
                g: 0.33944115,
                b: 0.45670915,
                a: 1.0,
            },
            text: Color {
                r: 0.972549,
                g: 0.972549,
                b: 0.9490196,
                a: 1.0,
            },
        },
        strongest: Pair {
            color: Color {
                r: 0.34630212,
                g: 0.3659168,
                b: 0.49404985,
                a: 1.0,
            },
            text: Color {
                r: 0.99999994,
                g: 0.99999994,
                b: 0.974098,
                a: 1.0,
            },
        },
    },
    primary: Primary {
        base: Pair {
            color: Color {
                r: 0.7411765,
                g: 0.5764706,
                b: 0.9764706,
                a: 1.0,
            },
            text: Color {
                r: 0.1735144,
                g: 0.12624136,
                b: 0.24104723,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.5959296,
                g: 0.46648842,
                b: 0.7876704,
                a: 1.0,
            },
            text: Color {
                r: 0.13182637,
                g: 0.09467486,
                b: 0.1868588,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.6192148,
                g: 0.45499736,
                b: 0.84358567,
                a: 1.0,
            },
            text: Color {
                r: 0.13850957,
                g: 0.091376744,
                b: 0.20290732,
                a: 1.0,
            },
        },
    },
    secondary: Secondary {
        base: Pair {
            color: Color {
                r: 0.5529569,
                g: 0.56193805,
                b: 0.6216835,
                a: 1.0,
            },
            text: Color {
                r: 0.11949258,
                g: 0.12207032,
                b: 0.13921812,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.5147831,
                g: 0.51939905,
                b: 0.5439602,
                a: 1.0,
            },
            text: Color {
                r: 0.10853615,
                g: 0.109860994,
                b: 0.116910405,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.6043786,
                g: 0.6189085,
                b: 0.721961,
                a: 1.0,
            },
            text: Color {
                r: 0.13425139,
                g: 0.13842168,
                b: 0.16799927,
                a: 1.0,
            },
        },
    },
    success: Success {
        base: Pair {
            color: Color {
                r: 0.3137255,
                g: 0.98039216,
                b: 0.48235294,
                a: 1.0,
            },
            text: Color {
                r: 0.05082965,
                g: 0.24217281,
                b: 0.099228196,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.2639003,
                g: 0.78749317,
                b: 0.40103856,
                a: 1.0,
            },
            text: Color {
                r: 0.036576197,
                g: 0.18680793,
                b: 0.07588979,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.076236315,
                g: 0.84751356,
                b: 0.35407254,
                a: 1.0,
            },
            text: Color {
                r: 0.0043426645,
                g: 0.20403469,
                b: 0.062409848,
                a: 1.0,
            },
        },
    },
    warning: Warning {
        base: Pair {
            color: Color {
                r: 0.94509804,
                g: 0.98039216,
                b: 0.54901963,
                a: 1.0,
            },
            text: Color {
                r: 0.23204285,
                g: 0.24217281,
                b: 0.11836254,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.7587528,
                g: 0.78749317,
                b: 0.45179737,
                a: 1.0,
            },
            text: Color {
                r: 0.17855906,
                g: 0.18680793,
                b: 0.09045831,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.8171529,
                g: 0.84951985,
                b: 0.41936386,
                a: 1.0,
            },
            text: Color {
                r: 0.19532073,
                g: 0.20461053,
                b: 0.08114941,
                a: 1.0,
            },
        },
    },
    danger: Danger {
        base: Pair {
            color: Color {
                r: 1.0,
                g: 0.33333334,
                b: 0.33333334,
                a: 1.0,
            },
            text: Color {
                r: 0.2478005,
                g: 0.056457393,
                b: 0.056457393,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.80274326,
                g: 0.28009328,
                b: 0.2918345,
                a: 1.0,
            },
            text: Color {
                r: 0.19118497,
                g: 0.041176707,
                b: 0.04454661,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.85679686,
                g: 0.18416736,
                b: 0.2158106,
                a: 1.0,
            },
            text: Color {
                r: 0.9934793,
                g: 0.978334,
                b: 0.97855717,
                a: 1.0,
            },
        },
    },
    is_dark: true,
};

pub(super) const NORD: Extended = Extended {
    background: Background {
        base: Pair {
            color: Color {
                r: 0.18039216,
                g: 0.20392157,
                b: 0.2509804,
                a: 1.0,
            },
            text: Color {
                r: 0.9254902,
                g: 0.9372549,
                b: 0.95686275,
                a: 1.0,
            },
        },
        weakest: Pair {
            color: Color {
                r: 0.20571193,
                g: 0.234144,
                b: 0.29114085,
                a: 1.0,
            },
            text: Color {
                r: 0.9254902,
                g: 0.9372549,
                b: 0.95686275,
                a: 1.0,
            },
        },
        weaker: Pair {
            color: Color {
                r: 0.24023485,
                g: 0.27541542,
                b: 0.3461298,
                a: 1.0,
            },
            text: Color {
                r: 0.9254902,
                g: 0.9372549,
                b: 0.95686275,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.26666582,
                g: 0.30705473,
                b: 0.38837892,
                a: 1.0,
            },
            text: Color {
                r: 0.9254902,
                g: 0.9372549,
                b: 0.95686275,
                a: 1.0,
            },
        },
        neutral: Pair {
            color: Color {
                r: 0.28902638,
                g: 0.333845,
                b: 0.4242066,
                a: 1.0,
            },
            text: Color {
                r: 0.9254902,
                g: 0.9372549,
                b: 0.95686275,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.31167826,
                g: 0.3610043,
                b: 0.4605713,
                a: 1.0,
            },
            text: Color {
                r: 0.9869415,
                g: 0.99999994,
                b: 0.99999994,
                a: 1.0,
            },
        },
        stronger: Pair {
            color: Color {
                r: 0.3346109,
                g: 0.38851815,
                b: 0.49745047,
                a: 1.0,
            },
            text: Color {
                r: 0.97976214,
                g: 0.98051614,
                b: 0.9824701,
                a: 1.0,
            },
        },
        strongest: Pair {
            color: Color {
                r: 0.35781428,
                g: 0.4163739,
                b: 0.53482366,
                a: 1.0,
            },
            text: Color {
                r: 0.98007005,
                g: 0.9809597,
                b: 0.98328,
                a: 1.0,
            },
        },
    },
    primary: Primary {
        base: Pair {
            color: Color {
                r: 0.56078434,
                g: 0.7372549,
                b: 0.73333335,
                a: 1.0,
            },
            text: Color {
                r: 0.12173917,
                g: 0.17238882,
                b: 0.17126328,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.45622236,
                g: 0.59735465,
                b: 0.6001035,
                a: 1.0,
            },
            text: Color {
                r: 0.09172834,
                g: 0.13223541,
                b: 0.13302436,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.369557,
                g: 0.6290248,
                b: 0.62541074,
                a: 1.0,
            },
            text: Color {
                r: 0.06685411,
                g: 0.1413252,
                b: 0.1402879,
                a: 1.0,
            },
        },
    },
    secondary: Secondary {
        base: Pair {
            color: Color {
                r: 0.53898704,
                g: 0.5733652,
                b: 0.64925474,
                a: 1.0,
            },
            text: Color {
                r: 0.11548304,
                g: 0.12535006,
                b: 0.1471315,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.4999597,
                g: 0.5210618,
                b: 0.56649196,
                a: 1.0,
            },
            text: Color {
                r: 0.10428163,
                g: 0.11033822,
                b: 0.123377346,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.58942145,
                g: 0.6403663,
                b: 0.75274897,
                a: 1.0,
            },
            text: Color {
                r: 0.12995845,
                g: 0.14458036,
                b: 0.17683583,
                a: 1.0,
            },
        },
    },
    success: Success {
        base: Pair {
            color: Color {
                r: 0.6392157,
                g: 0.74509805,
                b: 0.54901963,
                a: 1.0,
            },
            text: Color {
                r: 0.14425012,
                g: 0.17463994,
                b: 0.11836254,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.5175849,
                g: 0.60353345,
                b: 0.45878714,
                a: 1.0,
            },
            text: Color {
                r: 0.1093403,
                g: 0.1340088,
                b: 0.092464484,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.5021744,
                g: 0.63088506,
                b: 0.38505146,
                a: 1.0,
            },
            text: Color {
                r: 0.104917265,
                g: 0.14185911,
                b: 0.071301244,
                a: 1.0,
            },
        },
    },
    warning: Warning {
        base: Pair {
            color: Color {
                r: 0.92156863,
                g: 0.79607844,
                b: 0.54509807,
                a: 1.0,
            },
            text: Color {
                r: 0.22528955,
                g: 0.18927205,
                b: 0.117236994,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.7415082,
                g: 0.6437788,
                b: 0.4558376,
                a: 1.0,
            },
            text: Color {
                r: 0.17360958,
                g: 0.14555982,
                b: 0.09161792,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.7930196,
                g: 0.67073363,
                b: 0.42328054,
                a: 1.0,
            },
            text: Color {
                r: 0.1883941,
                g: 0.15329626,
                b: 0.082273565,
                a: 1.0,
            },
        },
    },
    danger: Danger {
        base: Pair {
            color: Color {
                r: 0.7490196,
                g: 0.38039216,
                b: 0.41568628,
                a: 1.0,
            },
            text: Color {
                r: 0.17576548,
                g: 0.06996396,
                b: 0.0800939,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.6042465,
                g: 0.32357463,
                b: 0.36072242,
                a: 1.0,
            },
            text: Color {
                r: 0.9849822,
                g: 0.97962433,
                b: 0.98011035,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.6493842,
                g: 0.23043019,
                b: 0.28959233,
                a: 1.0,
            },
            text: Color {
                r: 0.9869415,
                g: 0.99999994,
                b: 0.99999994,
                a: 1.0,
            },
        },
    },
    is_dark: true,
};

pub(super) const SOLARIZED_LIGHT: Extended = Extended {
    background: Background {
        base: Pair {
            color: Color {
                r: 0.99215686,
                g: 0.9647059,
                b: 0.8901961,
                a: 1.0,
            },
            text: Color {
                r: 0.22838113,
                g: 0.3790857,
                b: 0.43087605,
                a: 1.0,
            },
        },
        weakest: Pair {
            color: Color {
                r: 0.9528009,
                g: 0.9255472,
                b: 0.8515912,
                a: 1.0,
            },
            text: Color {
                r: 0.0,
                g: 0.27785757,
                b: 0.3488521,
                a: 1.0,
            },
        },
        weaker: Pair {
            color: Color {
                r: 0.9008025,
                g: 0.8738175,
                b: 0.80061996,
                a: 1.0,
            },
            text: Color {
                r: 0.0,
                g: 0.27785757,
                b: 0.3488521,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.8621698,
                g: 0.8353917,
                b: 0.7627784,
                a: 1.0,
            },
            text: Color {
                r: 0.0,
                g: 0.27785757,
                b: 0.3488521,
                a: 1.0,
            },
        },
        neutral: Pair {
            color: Color {
                r: 0.830222,
                g: 0.8036202,
                b: 0.7315044,
                a: 1.0,
            },
            text: Color {
                r: 0.0,
                g: 0.27785757,
                b: 0.3488521,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.79850334,
                g: 0.7720811,
                b: 0.70047283,
                a: 1.0,
            },
            text: Color {
                r: 0.18996802,
                g: 0.18238443,
                b: 0.16183186,
                a: 1.0,
            },
        },
        stronger: Pair {
            color: Color {
                r: 0.7670182,
                g: 0.7407794,
                b: 0.6696894,
                a: 1.0,
            },
            text: Color {
                r: 0.18093133,
                g: 0.1734004,
                b: 0.15299654,
                a: 1.0,
            },
        },
        strongest: Pair {
            color: Color {
                r: 0.7357724,
                g: 0.7097211,
                b: 0.6391604,
                a: 1.0,
            },
            text: Color {
                r: 0.17196333,
                g: 0.1644862,
                b: 0.14423427,
                a: 1.0,
            },
        },
    },
    primary: Primary {
        base: Pair {
            color: Color {
                r: 0.16470589,
                g: 0.6313726,
                b: 0.59607846,
                a: 1.0,
            },
            text: Color {
                r: 0.014957075,
                g: 0.14199907,
                b: 0.13186908,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.67025554,
                g: 0.78726876,
                b: 0.7324871,
                a: 1.0,
            },
            text: Color {
                r: 0.15315902,
                g: 0.18674353,
                b: 0.17102039,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.0,
                g: 0.5228777,
                b: 0.48656648,
                a: 1.0,
            },
            text: Color {
                r: 0.0,
                g: 0.11085943,
                b: 0.10043756,
                a: 1.0,
            },
        },
    },
    secondary: Secondary {
        base: Pair {
            color: Color {
                r: 0.6281789,
                g: 0.63137394,
                b: 0.59305084,
                a: 1.0,
            },
            text: Color {
                r: 0.1410824,
                g: 0.14199942,
                b: 0.13100013,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.72258353,
                g: 0.72105867,
                b: 0.6773268,
                a: 1.0,
            },
            text: Color {
                r: 0.16817793,
                g: 0.16774026,
                b: 0.15518856,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.53968513,
                g: 0.5488626,
                b: 0.51733196,
                a: 1.0,
            },
            text: Color {
                r: 0.1156834,
                g: 0.11831745,
                b: 0.109267704,
                a: 1.0,
            },
        },
    },
    success: Success {
        base: Pair {
            color: Color {
                r: 0.52156866,
                g: 0.6,
                b: 0.0,
                a: 1.0,
            },
            text: Color {
                r: 0.1104837,
                g: 0.13299465,
                b: 0.0,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.75708735,
                g: 0.77342564,
                b: 0.59022856,
                a: 1.0,
            },
            text: Color {
                r: 0.17808104,
                g: 0.18277037,
                b: 0.1301901,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.40627143,
                g: 0.4829495,
                b: 0.0,
                a: 1.0,
            },
            text: Color {
                r: 0.9807945,
                g: 0.9821754,
                b: 0.9776915,
                a: 1.0,
            },
        },
    },
    warning: Warning {
        base: Pair {
            color: Color {
                r: 0.70980394,
                g: 0.5372549,
                b: 0.0,
                a: 1.0,
            },
            text: Color {
                r: 0.16451001,
                g: 0.11498589,
                b: 0.0,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.83794177,
                g: 0.7475595,
                b: 0.59022856,
                a: 1.0,
            },
            text: Color {
                r: 0.20128742,
                g: 0.17534637,
                b: 0.1301901,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.6063592,
                g: 0.41029307,
                b: 0.0,
                a: 1.0,
            },
            text: Color {
                r: 0.9850381,
                g: 0.9808597,
                b: 0.9776915,
                a: 1.0,
            },
        },
    },
    danger: Danger {
        base: Pair {
            color: Color {
                r: 0.8627451,
                g: 0.19607843,
                b: 0.18431373,
                a: 1.0,
            },
            text: Color {
                r: 0.993725,
                g: 0.9784135,
                b: 0.97833496,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.9174158,
                g: 0.65592736,
                b: 0.604917,
                a: 1.0,
            },
            text: Color {
                r: 0.22409764,
                g: 0.14904663,
                b: 0.13440591,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.99999994,
                g: 0.05040975,
                b: 0.14120838,
                a: 1.0,
            },
            text: Color {
                r: 0.2478005,
                g: 0.0025664954,
                b: 0.011401153,
                a: 1.0,
            },
        },
    },
    is_dark: false,
};

pub(super) const SOLARIZED_DARK: Extended = Extended {
    background: Background {
        base: Pair {
            color: Color {
                r: 0.0,
                g: 0.16862746,
                b: 0.21176471,
                a: 1.0,
            },
            text: Color {
                r: 0.6158679,
                g: 0.7064705,
                b: 0.7171513,
                a: 1.0,
            },
        },
        weakest: Pair {
            color: Color {
                r: 0.0,
                g: 0.20219725,
                b: 0.25684986,
                a: 1.0,
            },
            text: Color {
                r: 0.6158679,
                g: 0.7064705,
                b: 0.7171513,
                a: 1.0,
            },
        },
        weaker: Pair {
            color: Color {
                r: 0.0,
                g: 0.24821553,
                b: 0.318967,
                a: 1.0,
            },
            text: Color {
                r: 0.7211093,
                g: 0.8368654,
                b: 0.85053027,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.0,
                g: 0.28361198,
                b: 0.36693513,
                a: 1.0,
            },
            text: Color {
                r: 0.7211093,
                g: 0.8368654,
                b: 0.85053027,
                a: 1.0,
            },
        },
        neutral: Pair {
            color: Color {
                r: 0.0,
                g: 0.3136532,
                b: 0.40774778,
                a: 1.0,
            },
            text: Color {
                r: 0.9776915,
                g: 0.9795051,
                b: 0.98081833,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.0,
                g: 0.34416625,
                b: 0.44928122,
                a: 1.0,
            },
            text: Color {
                r: 0.9776915,
                g: 0.9798859,
                b: 0.9815329,
                a: 1.0,
            },
        },
        stronger: Pair {
            color: Color {
                r: 0.0,
                g: 0.37513128,
                b: 0.4915002,
                a: 1.0,
            },
            text: Color {
                r: 0.9776915,
                g: 0.9803161,
                b: 0.9823479,
                a: 1.0,
            },
        },
        strongest: Pair {
            color: Color {
                r: 0.0,
                g: 0.40653023,
                b: 0.5343735,
                a: 1.0,
            },
            text: Color {
                r: 0.9776915,
                g: 0.98079866,
                b: 0.98326975,
                a: 1.0,
            },
        },
    },
    primary: Primary {
        base: Pair {
            color: Color {
                r: 0.16470589,
                g: 0.6313726,
                b: 0.59607846,
                a: 1.0,
            },
            text: Color {
                r: 0.014957075,
                g: 0.14199907,
                b: 0.13186908,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.12258435,
                g: 0.5100939,
                b: 0.4880526,
                a: 1.0,
            },
            text: Color {
                r: 0.97800606,
                g: 0.98273593,
                b: 0.9822779,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.0,
                g: 0.5228777,
                b: 0.48656648,
                a: 1.0,
            },
            text: Color {
                r: 0.0,
                g: 0.11085943,
                b: 0.10043756,
                a: 1.0,
            },
        },
    },
    secondary: Secondary {
        base: Pair {
            color: Color {
                r: 0.23584741,
                g: 0.44823927,
                b: 0.5456908,
                a: 1.0,
            },
            text: Color {
                r: 0.9787188,
                g: 0.9815139,
                b: 0.98352927,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.23584741,
                g: 0.3680014,
                b: 0.4231669,
                a: 1.0,
            },
            text: Color {
                r: 0.9787188,
                g: 0.9802131,
                b: 0.9810737,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.23584741,
                g: 0.545369,
                b: 0.68942404,
                a: 1.0,
            },
            text: Color {
                r: 0.029323993,
                g: 0.11731475,
                b: 0.15866065,
                a: 1.0,
            },
        },
    },
    success: Success {
        base: Pair {
            color: Color {
                r: 0.52156866,
                g: 0.6,
                b: 0.0,
                a: 1.0,
            },
            text: Color {
                r: 0.1104837,
                g: 0.13299465,
                b: 0.0,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.4110302,
                g: 0.48541743,
                b: 0.12710422,
                a: 1.0,
            },
            text: Color {
                r: 0.98087174,
                g: 0.9822249,
                b: 0.9780256,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.40627143,
                g: 0.4829495,
                b: 0.0,
                a: 1.0,
            },
            text: Color {
                r: 0.9807945,
                g: 0.9821754,
                b: 0.9776915,
                a: 1.0,
            },
        },
    },
    warning: Warning {
        base: Pair {
            color: Color {
                r: 0.70980394,
                g: 0.5372549,
                b: 0.0,
                a: 1.0,
            },
            text: Color {
                r: 0.16451001,
                g: 0.11498589,
                b: 0.0,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.5631774,
                g: 0.43631718,
                b: 0.12710422,
                a: 1.0,
            },
            text: Color {
                r: 0.98394376,
                g: 0.98130065,
                b: 0.9780256,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.6063592,
                g: 0.41029307,
                b: 0.0,
                a: 1.0,
            },
            text: Color {
                r: 0.9850381,
                g: 0.9808597,
                b: 0.9776915,
                a: 1.0,
            },
        },
    },
    danger: Danger {
        base: Pair {
            color: Color {
                r: 0.8627451,
                g: 0.19607843,
                b: 0.18431373,
                a: 1.0,
            },
            text: Color {
                r: 0.993725,
                g: 0.9784135,
                b: 0.97833496,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.6867971,
                g: 0.18562284,
                b: 0.1958006,
                a: 1.0,
            },
            text: Color {
                r: 0.987353,
                g: 0.9783434,
                b: 0.9784115,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.99999994,
                g: 0.05040975,
                b: 0.14120838,
                a: 1.0,
            },
            text: Color {
                r: 0.2478005,
                g: 0.0025664954,
                b: 0.011401153,
                a: 1.0,
            },
        },
    },
    is_dark: true,
};

pub(super) const GRUVBOX_LIGHT: Extended = Extended {
    background: Background {
        base: Pair {
            color: Color {
                r: 0.9843137,
                g: 0.94509804,
                b: 0.78039217,
                a: 1.0,
            },
            text: Color {
                r: 0.15686275,
                g: 0.15686275,
                b: 0.15686275,
                a: 1.0,
            },
        },
        weakest: Pair {
            color: Color {
                r: 0.9450349,
                g: 0.9060355,
                b: 0.7424473,
                a: 1.0,
            },
            text: Color {
                r: 0.15686275,
                g: 0.15686275,
                b: 0.15686275,
                a: 1.0,
            },
        },
        weaker: Pair {
            color: Color {
                r: 0.8931423,
                g: 0.8544358,
                b: 0.6923658,
                a: 1.0,
            },
            text: Color {
                r: 0.15686275,
                g: 0.15686275,
                b: 0.15686275,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.8545919,
                g: 0.8161085,
                b: 0.65519786,
                a: 1.0,
            },
            text: Color {
                r: 0.15686275,
                g: 0.15686275,
                b: 0.15686275,
                a: 1.0,
            },
        },
        neutral: Pair {
            color: Color {
                r: 0.8227143,
                g: 0.78441995,
                b: 0.62448835,
                a: 1.0,
            },
            text: Color {
                r: 0.15686275,
                g: 0.15686275,
                b: 0.15686275,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.79106736,
                g: 0.7529644,
                b: 0.59402347,
                a: 1.0,
            },
            text: Color {
                r: 0.15686275,
                g: 0.15686275,
                b: 0.15686275,
                a: 1.0,
            },
        },
        stronger: Pair {
            color: Color {
                r: 0.75965625,
                g: 0.7217469,
                b: 0.563808,
                a: 1.0,
            },
            text: Color {
                r: 0.15686275,
                g: 0.15686275,
                b: 0.15686275,
                a: 1.0,
            },
        },
        strongest: Pair {
            color: Color {
                r: 0.7284863,
                g: 0.6907731,
                b: 0.53384674,
                a: 1.0,
            },
            text: Color {
                r: 0.15686275,
                g: 0.15686275,
                b: 0.15686275,
                a: 1.0,
            },
        },
    },
    primary: Primary {
        base: Pair {
            color: Color {
                r: 0.27058825,
                g: 0.52156866,
                b: 0.53333336,
                a: 1.0,
            },
            text: Color {
                r: 0.038444262,
                g: 0.1104837,
                b: 0.11386035,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.68112737,
                g: 0.7304481,
                b: 0.6469878,
                a: 1.0,
            },
            text: Color {
                r: 0.15686275,
                g: 0.15686275,
                b: 0.15686275,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.285935,
                g: 0.65698105,
                b: 0.6743616,
                a: 1.0,
            },
            text: Color {
                r: 0.065991685,
                g: 0.06599086,
                b: 0.06599073,
                a: 1.0,
            },
        },
    },
    secondary: Secondary {
        base: Pair {
            color: Color {
                r: 0.58583814,
                g: 0.55588746,
                b: 0.4321405,
                a: 1.0,
            },
            text: Color {
                r: 0.0058639245,
                g: 0.005863481,
                b: 0.005863422,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.6863569,
                g: 0.655631,
                b: 0.52769583,
                a: 1.0,
            },
            text: Color {
                r: 0.15686275,
                g: 0.15686275,
                b: 0.15686275,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.48909324,
                g: 0.46004528,
                b: 0.34130955,
                a: 1.0,
            },
            text: Color {
                r: 0.98229903,
                g: 0.9817321,
                b: 0.97984844,
                a: 1.0,
            },
        },
    },
    success: Success {
        base: Pair {
            color: Color {
                r: 0.59607846,
                g: 0.5921569,
                b: 0.101960786,
                a: 1.0,
            },
            text: Color {
                r: 0.065991685,
                g: 0.06599086,
                b: 0.06599073,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.7823046,
                g: 0.75955486,
                b: 0.52166826,
                a: 1.0,
            },
            text: Color {
                r: 0.15686275,
                g: 0.15686275,
                b: 0.15686275,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.48560923,
                g: 0.4731912,
                b: 0.0,
                a: 1.0,
            },
            text: Color {
                r: 0.9822287,
                g: 0.98198324,
                b: 0.9776915,
                a: 1.0,
            },
        },
    },
    warning: Warning {
        base: Pair {
            color: Color {
                r: 0.84313726,
                g: 0.6,
                b: 0.12941177,
                a: 1.0,
            },
            text: Color {
                r: 0.065991685,
                g: 0.06599086,
                b: 0.06599073,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.9031198,
                g: 0.7629838,
                b: 0.52465487,
                a: 1.0,
            },
            text: Color {
                r: 0.15686275,
                g: 0.15686275,
                b: 0.15686275,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.71484995,
                g: 0.47856838,
                b: 0.0,
                a: 1.0,
            },
            text: Color {
                r: 0.16595829,
                g: 0.098141976,
                b: 0.0,
                a: 1.0,
            },
        },
    },
    danger: Danger {
        base: Pair {
            color: Color {
                r: 0.8,
                g: 0.14117648,
                b: 0.11372549,
                a: 1.0,
            },
            text: Color {
                r: 0.9912415,
                g: 0.97809094,
                b: 0.9779697,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.87987334,
                g: 0.6361907,
                b: 0.5228687,
                a: 1.0,
            },
            text: Color {
                r: 0.15686275,
                g: 0.15686275,
                b: 0.15686275,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.99999994,
                g: 0.0,
                b: 0.0,
                a: 1.0,
            },
            text: Color {
                r: 0.2478005,
                g: 0.0,
                b: 0.0,
                a: 1.0,
            },
        },
    },
    is_dark: false,
};

pub(super) const GRUVBOX_DARK: Extended = Extended {
    background: Background {
        base: Pair {
            color: Color {
                r: 0.15686275,
                g: 0.15686275,
                b: 0.15686275,
                a: 1.0,
            },
            text: Color {
                r: 0.9843137,
                g: 0.94509804,
                b: 0.78039217,
                a: 1.0,
            },
        },
        weakest: Pair {
            color: Color {
                r: 0.1859389,
                g: 0.18593892,
                b: 0.18593884,
                a: 1.0,
            },
            text: Color {
                r: 0.9843137,
                g: 0.94509804,
                b: 0.78039217,
                a: 1.0,
            },
        },
        weaker: Pair {
            color: Color {
                r: 0.22581932,
                g: 0.22581914,
                b: 0.22581911,
                a: 1.0,
            },
            text: Color {
                r: 0.9843137,
                g: 0.94509804,
                b: 0.78039217,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.25650188,
                g: 0.25650173,
                b: 0.25650167,
                a: 1.0,
            },
            text: Color {
                r: 0.9843137,
                g: 0.94509804,
                b: 0.78039217,
                a: 1.0,
            },
        },
        neutral: Pair {
            color: Color {
                r: 0.28254378,
                g: 0.2825437,
                b: 0.28254363,
                a: 1.0,
            },
            text: Color {
                r: 0.9843137,
                g: 0.94509804,
                b: 0.78039217,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.30899414,
                g: 0.30899402,
                b: 0.30899397,
                a: 1.0,
            },
            text: Color {
                r: 0.9843137,
                g: 0.94509804,
                b: 0.78039217,
                a: 1.0,
            },
        },
        stronger: Pair {
            color: Color {
                r: 0.33583486,
                g: 0.3358347,
                b: 0.33583465,
                a: 1.0,
            },
            text: Color {
                r: 0.9843137,
                g: 0.94509804,
                b: 0.78039217,
                a: 1.0,
            },
        },
        strongest: Pair {
            color: Color {
                r: 0.3630495,
                g: 0.3630494,
                b: 0.3630493,
                a: 1.0,
            },
            text: Color {
                r: 0.99999994,
                g: 0.99999994,
                b: 0.801105,
                a: 1.0,
            },
        },
    },
    primary: Primary {
        base: Pair {
            color: Color {
                r: 0.27058825,
                g: 0.52156866,
                b: 0.53333336,
                a: 1.0,
            },
            text: Color {
                r: 0.038444262,
                g: 0.1104837,
                b: 0.11386035,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.23262191,
                g: 0.42254168,
                b: 0.4317388,
                a: 1.0,
            },
            text: Color {
                r: 0.97869164,
                g: 0.98106307,
                b: 0.98122066,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.285935,
                g: 0.65698105,
                b: 0.6743616,
                a: 1.0,
            },
            text: Color {
                r: 0.04285337,
                g: 0.14934903,
                b: 0.15433753,
                a: 1.0,
            },
        },
    },
    secondary: Secondary {
        base: Pair {
            color: Color {
                r: 0.56543225,
                g: 0.54941857,
                b: 0.48561472,
                a: 1.0,
            },
            text: Color {
                r: 0.1230732,
                g: 0.11847704,
                b: 0.100164376,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.522797,
                g: 0.5050432,
                b: 0.43281588,
                a: 1.0,
            },
            text: Color {
                r: 0.110836245,
                g: 0.105740644,
                b: 0.08501034,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.62335986,
                g: 0.6092776,
                b: 0.5542971,
                a: 1.0,
            },
            text: Color {
                r: 0.13969928,
                g: 0.13565746,
                b: 0.11987724,
                a: 1.0,
            },
        },
    },
    success: Success {
        base: Pair {
            color: Color {
                r: 0.59607846,
                g: 0.5921569,
                b: 0.101960786,
                a: 1.0,
            },
            text: Color {
                r: 0.13186908,
                g: 0.13074356,
                b: 0.006673066,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.48100716,
                g: 0.4779184,
                b: 0.12674233,
                a: 1.0,
            },
            text: Color {
                r: 0.09884194,
                g: 0.09795543,
                b: 0.009486834,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.48560923,
                g: 0.4731912,
                b: 0.0,
                a: 1.0,
            },
            text: Color {
                r: 0.9822287,
                g: 0.98198324,
                b: 0.9776915,
                a: 1.0,
            },
        },
    },
    warning: Warning {
        base: Pair {
            color: Color {
                r: 0.84313726,
                g: 0.6,
                b: 0.12941177,
                a: 1.0,
            },
            text: Color {
                r: 0.20277861,
                g: 0.13299465,
                b: 0.009824701,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.67720723,
                g: 0.48409694,
                b: 0.14104092,
                a: 1.0,
            },
            text: Color {
                r: 0.15515426,
                g: 0.099728756,
                b: 0.011377812,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.71484995,
                g: 0.47856838,
                b: 0.0,
                a: 1.0,
            },
            text: Color {
                r: 0.16595829,
                g: 0.098141976,
                b: 0.0,
                a: 1.0,
            },
        },
    },
    danger: Danger {
        base: Pair {
            color: Color {
                r: 0.8,
                g: 0.14117648,
                b: 0.11372549,
                a: 1.0,
            },
            text: Color {
                r: 0.9912415,
                g: 0.97809094,
                b: 0.9779697,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.6427816,
                g: 0.14765543,
                b: 0.13266057,
                a: 1.0,
            },
            text: Color {
                r: 0.9843137,
                g: 0.94509804,
                b: 0.78039217,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.99999994,
                g: 0.0,
                b: 0.0,
                a: 1.0,
            },
            text: Color {
                r: 0.2478005,
                g: 0.0,
                b: 0.0,
                a: 1.0,
            },
        },
    },
    is_dark: true,
};

pub(super) const CATPPUCCIN_LATTE: Extended = Extended {
    background: Background {
        base: Pair {
            color: Color {
                r: 0.9372549,
                g: 0.94509804,
                b: 0.9607843,
                a: 1.0,
            },
            text: Color {
                r: 0.29803923,
                g: 0.30980393,
                b: 0.4117647,
                a: 1.0,
            },
        },
        weakest: Pair {
            color: Color {
                r: 0.89073384,
                g: 0.9065646,
                b: 0.93826723,
                a: 1.0,
            },
            text: Color {
                r: 0.29803923,
                g: 0.30980393,
                b: 0.4117647,
                a: 1.0,
            },
        },
        weaker: Pair {
            color: Color {
                r: 0.8293547,
                g: 0.85554993,
                b: 0.9081175,
                a: 1.0,
            },
            text: Color {
                r: 0.18881133,
                g: 0.19883475,
                b: 0.3398192,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.7838228,
                g: 0.8175625,
                b: 0.8854066,
                a: 1.0,
            },
            text: Color {
                r: 0.18881133,
                g: 0.19883475,
                b: 0.3398192,
                a: 1.0,
            },
        },
        neutral: Pair {
            color: Color {
                r: 0.7462165,
                g: 0.78608674,
                b: 0.8664139,
                a: 1.0,
            },
            text: Color {
                r: 0.18881133,
                g: 0.19883475,
                b: 0.3398192,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.7089249,
                g: 0.75477463,
                b: 0.8473583,
                a: 1.0,
            },
            text: Color {
                r: 0.18881133,
                g: 0.19883475,
                b: 0.3398192,
                a: 1.0,
            },
        },
        stronger: Pair {
            color: Color {
                r: 0.6719543,
                g: 0.72362643,
                b: 0.8282384,
                a: 1.0,
            },
            text: Color {
                r: 0.18881133,
                g: 0.19883475,
                b: 0.3398192,
                a: 1.0,
            },
        },
        strongest: Pair {
            color: Color {
                r: 0.6353134,
                g: 0.6926414,
                b: 0.80905205,
                a: 1.0,
            },
            text: Color {
                r: 0.09355324,
                g: 0.087869324,
                b: 0.26587367,
                a: 1.0,
            },
        },
    },
    primary: Primary {
        base: Pair {
            color: Color {
                r: 0.11764706,
                g: 0.4,
                b: 0.9607843,
                a: 1.0,
            },
            text: Color {
                r: 0.97798544,
                g: 0.98069435,
                b: 0.99808747,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.62867904,
                g: 0.688345,
                b: 0.96078426,
                a: 1.0,
            },
            text: Color {
                r: 0.09355324,
                g: 0.087869324,
                b: 0.26587367,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.0022294163,
                g: 0.4692514,
                b: 0.99999994,
                a: 1.0,
            },
            text: Color {
                r: 0.00011147081,
                g: 0.09546787,
                b: 0.2478005,
                a: 1.0,
            },
        },
    },
    secondary: Secondary {
        base: Pair {
            color: Color {
                r: 0.5328412,
                g: 0.5783179,
                b: 0.68583137,
                a: 1.0,
            },
            text: Color {
                r: 0.11371908,
                g: 0.12677157,
                b: 0.15762952,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.6460538,
                g: 0.6738809,
                b: 0.74308306,
                a: 1.0,
            },
            text: Color {
                r: 0.09355324,
                g: 0.087869324,
                b: 0.26587367,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.42761418,
                g: 0.48705786,
                b: 0.62871337,
                a: 1.0,
            },
            text: Color {
                r: 0.08351738,
                g: 0.1005786,
                b: 0.1412358,
                a: 1.0,
            },
        },
    },
    success: Success {
        base: Pair {
            color: Color {
                r: 0.2509804,
                g: 0.627451,
                b: 0.16862746,
                a: 1.0,
            },
            text: Color {
                r: 0.033120077,
                g: 0.14087349,
                b: 0.015605829,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.6468741,
                g: 0.77527744,
                b: 0.6497508,
                a: 1.0,
            },
            text: Color {
                r: 0.18881133,
                g: 0.19883475,
                b: 0.3398192,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.0,
                g: 0.5128739,
                b: 0.0,
                a: 1.0,
            },
            text: Color {
                r: 0.9776915,
                g: 0.9827954,
                b: 0.9776915,
                a: 1.0,
            },
        },
    },
    warning: Warning {
        base: Pair {
            color: Color {
                r: 0.8745098,
                g: 0.5568628,
                b: 0.11372549,
                a: 1.0,
            },
            text: Color {
                r: 0.09355324,
                g: 0.087869324,
                b: 0.26587367,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.9003016,
                g: 0.7445992,
                b: 0.6442125,
                a: 1.0,
            },
            text: Color {
                r: 0.18881133,
                g: 0.19883475,
                b: 0.3398192,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.74350744,
                g: 0.43549663,
                b: 0.0,
                a: 1.0,
            },
            text: Color {
                r: 0.1741834,
                g: 0.08577975,
                b: 0.0,
                a: 1.0,
            },
        },
    },
    danger: Danger {
        base: Pair {
            color: Color {
                r: 0.8235294,
                g: 0.05882353,
                b: 0.22352941,
                a: 1.0,
            },
            text: Color {
                r: 0.992145,
                g: 0.9777996,
                b: 0.9786175,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.8713744,
                g: 0.63001853,
                b: 0.6574667,
                a: 1.0,
            },
            text: Color {
                r: 0.09355324,
                g: 0.087869324,
                b: 0.26587367,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.99999994,
                g: 0.0,
                b: 0.23274529,
                a: 1.0,
            },
            text: Color {
                r: 0.2478005,
                g: 0.0,
                b: 0.028578954,
                a: 1.0,
            },
        },
    },
    is_dark: false,
};

pub(super) const CATPPUCCIN_FRAPPE: Extended = Extended {
    background: Background {
        base: Pair {
            color: Color {
                r: 0.1882353,
                g: 0.20392157,
                b: 0.27450982,
                a: 1.0,
            },
            text: Color {
                r: 0.7764706,
                g: 0.8156863,
                b: 0.9607843,
                a: 1.0,
            },
        },
        weakest: Pair {
            color: Color {
                r: 0.21450415,
                g: 0.23316538,
                b: 0.3184711,
                a: 1.0,
            },
            text: Color {
                r: 0.7764706,
                g: 0.8156863,
                b: 0.9607843,
                a: 1.0,
            },
        },
        weaker: Pair {
            color: Color {
                r: 0.2503543,
                g: 0.27304706,
                b: 0.378671,
                a: 1.0,
            },
            text: Color {
                r: 0.7764706,
                g: 0.8156863,
                b: 0.9607843,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.27782202,
                g: 0.30358738,
                b: 0.42492932,
                a: 1.0,
            },
            text: Color {
                r: 0.89351636,
                g: 0.942741,
                b: 0.99999994,
                a: 1.0,
            },
        },
        neutral: Pair {
            color: Color {
                r: 0.30107108,
                g: 0.3294283,
                b: 0.46416014,
                a: 1.0,
            },
            text: Color {
                r: 0.89351636,
                g: 0.942741,
                b: 0.99999994,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.32463208,
                g: 0.35560995,
                b: 0.50398207,
                a: 1.0,
            },
            text: Color {
                r: 0.9323719,
                g: 0.9906332,
                b: 0.99999994,
                a: 1.0,
            },
        },
        stronger: Pair {
            color: Color {
                r: 0.348493,
                g: 0.38212,
                b: 0.5443702,
                a: 1.0,
            },
            text: Color {
                r: 0.97994334,
                g: 0.98041946,
                b: 0.98349863,
                a: 1.0,
            },
        },
        strongest: Pair {
            color: Color {
                r: 0.3726439,
                g: 0.40894642,
                b: 0.5853021,
                a: 1.0,
            },
            text: Color {
                r: 0.98028,
                g: 0.98083776,
                b: 0.98449177,
                a: 1.0,
            },
        },
    },
    primary: Primary {
        base: Pair {
            color: Color {
                r: 0.54901963,
                g: 0.6666667,
                b: 0.93333334,
                a: 1.0,
            },
            text: Color {
                r: 0.11836254,
                g: 0.15212896,
                b: 0.22866622,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.44818062,
                g: 0.5419289,
                b: 0.759532,
                a: 1.0,
            },
            text: Color {
                r: 0.08942024,
                g: 0.1163274,
                b: 0.17878267,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.4094162,
                g: 0.5399815,
                b: 0.8486347,
                a: 1.0,
            },
            text: Color {
                r: 0.0782943,
                g: 0.11576844,
                b: 0.20435649,
                a: 1.0,
            },
        },
    },
    secondary: Secondary {
        base: Pair {
            color: Color {
                r: 0.48959816,
                g: 0.5246104,
                b: 0.6828464,
                a: 1.0,
            },
            text: Color {
                r: 0.10130768,
                g: 0.11135671,
                b: 0.15677279,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.4406111,
                g: 0.4686628,
                b: 0.5868661,
                a: 1.0,
            },
            text: Color {
                r: 0.08724769,
                g: 0.09529894,
                b: 0.12922502,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.55082154,
                g: 0.5943247,
                b: 0.8011292,
                a: 1.0,
            },
            text: Color {
                r: 0.11887971,
                g: 0.13136575,
                b: 0.19072169,
                a: 1.0,
            },
        },
    },
    success: Success {
        base: Pair {
            color: Color {
                r: 0.6509804,
                g: 0.81960785,
                b: 0.5372549,
                a: 1.0,
            },
            text: Color {
                r: 0.14762679,
                g: 0.19602531,
                b: 0.11498589,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.52773726,
                g: 0.6623974,
                b: 0.4548363,
                a: 1.0,
            },
            text: Color {
                r: 0.112254165,
                g: 0.15090361,
                b: 0.091330536,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.53025806,
                g: 0.6934858,
                b: 0.4172038,
                a: 1.0,
            },
            text: Color {
                r: 0.11297766,
                g: 0.15982646,
                b: 0.080529444,
                a: 1.0,
            },
        },
    },
    warning: Warning {
        base: Pair {
            color: Color {
                r: 0.8980392,
                g: 0.78431374,
                b: 0.5647059,
                a: 1.0,
            },
            text: Color {
                r: 0.21853629,
                g: 0.18589541,
                b: 0.12286473,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.723338,
                g: 0.6344794,
                b: 0.47523987,
                a: 1.0,
            },
            text: Color {
                r: 0.16839448,
                g: 0.14289075,
                b: 0.09718666,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.7702044,
                g: 0.659507,
                b: 0.4438497,
                a: 1.0,
            },
            text: Color {
                r: 0.18184584,
                g: 0.150074,
                b: 0.08817723,
                a: 1.0,
            },
        },
    },
    danger: Danger {
        base: Pair {
            color: Color {
                r: 0.90588236,
                g: 0.50980395,
                b: 0.5176471,
                a: 1.0,
            },
            text: Color {
                r: 0.22078738,
                g: 0.10710705,
                b: 0.10935814,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.72958714,
                g: 0.42047483,
                b: 0.44037423,
                a: 1.0,
            },
            text: Color {
                r: 0.17018807,
                g: 0.08146828,
                b: 0.0871797,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.80573577,
                g: 0.36037996,
                b: 0.38172847,
                a: 1.0,
            },
            text: Color {
                r: 0.19204384,
                g: 0.06422017,
                b: 0.07034751,
                a: 1.0,
            },
        },
    },
    is_dark: true,
};

pub(super) const CATPPUCCIN_MACCHIATO: Extended = Extended {
    background: Background {
        base: Pair {
            color: Color {
                r: 0.14117648,
                g: 0.15294118,
                b: 0.22745098,
                a: 1.0,
            },
            text: Color {
                r: 0.7921569,
                g: 0.827451,
                b: 0.9607843,
                a: 1.0,
            },
        },
        weakest: Pair {
            color: Color {
                r: 0.16614026,
                g: 0.1802738,
                b: 0.27323872,
                a: 1.0,
            },
            text: Color {
                r: 0.7921569,
                g: 0.827451,
                b: 0.9607843,
                a: 1.0,
            },
        },
        weaker: Pair {
            color: Color {
                r: 0.20036185,
                g: 0.21762997,
                b: 0.33623946,
                a: 1.0,
            },
            text: Color {
                r: 0.7921569,
                g: 0.827451,
                b: 0.9607843,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.22667816,
                g: 0.24629033,
                b: 0.38483876,
                a: 1.0,
            },
            text: Color {
                r: 0.7921569,
                g: 0.827451,
                b: 0.9607843,
                a: 1.0,
            },
        },
        neutral: Pair {
            color: Color {
                r: 0.2490071,
                g: 0.27057216,
                b: 0.42616084,
                a: 1.0,
            },
            text: Color {
                r: 0.7921569,
                g: 0.827451,
                b: 0.9607843,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.2716796,
                g: 0.29520068,
                b: 0.46819085,
                a: 1.0,
            },
            text: Color {
                r: 0.91077316,
                g: 0.955012,
                b: 0.99999994,
                a: 1.0,
            },
        },
        stronger: Pair {
            color: Color {
                r: 0.29468083,
                g: 0.3201622,
                b: 0.51089543,
                a: 1.0,
            },
            text: Color {
                r: 0.91077316,
                g: 0.955012,
                b: 0.99999994,
                a: 1.0,
            },
        },
        strongest: Pair {
            color: Color {
                r: 0.3179971,
                g: 0.3454446,
                b: 0.5542445,
                a: 1.0,
            },
            text: Color {
                r: 0.93930495,
                g: 0.9914914,
                b: 0.99999994,
                a: 1.0,
            },
        },
    },
    primary: Primary {
        base: Pair {
            color: Color {
                r: 0.5411765,
                g: 0.6784314,
                b: 0.95686275,
                a: 1.0,
            },
            text: Color {
                r: 0.116111435,
                g: 0.1555056,
                b: 0.23541948,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.436048,
                g: 0.54574025,
                b: 0.77340126,
                a: 1.0,
            },
            text: Color {
                r: 0.085938014,
                g: 0.11742131,
                b: 0.18276334,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.39859664,
                g: 0.5514445,
                b: 0.87139934,
                a: 1.0,
            },
            text: Color {
                r: 0.07518893,
                g: 0.1190585,
                b: 0.21089023,
                a: 1.0,
            },
        },
    },
    secondary: Secondary {
        base: Pair {
            color: Color {
                r: 0.4662227,
                g: 0.4939822,
                b: 0.6627805,
                a: 1.0,
            },
            text: Color {
                r: 0.0945986,
                g: 0.102566,
                b: 0.15101358,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.4259028,
                g: 0.44896156,
                b: 0.56629264,
                a: 1.0,
            },
            text: Color {
                r: 0.98112017,
                g: 0.98152703,
                b: 0.9840192,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.5195058,
                g: 0.5530955,
                b: 0.78605795,
                a: 1.0,
            },
            text: Color {
                r: 0.10989163,
                g: 0.119532384,
                b: 0.186396,
                a: 1.0,
            },
        },
    },
    success: Success {
        base: Pair {
            color: Color {
                r: 0.6509804,
                g: 0.85490197,
                b: 0.58431375,
                a: 1.0,
            },
            text: Color {
                r: 0.14762679,
                g: 0.20615527,
                b: 0.12849247,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.5228999,
                g: 0.6863365,
                b: 0.48142666,
                a: 1.0,
            },
            text: Color {
                r: 0.110865794,
                g: 0.15777451,
                b: 0.098962344,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.52925324,
                g: 0.7277404,
                b: 0.46364295,
                a: 1.0,
            },
            text: Color {
                r: 0.112689294,
                g: 0.169658,
                b: 0.09385816,
                a: 1.0,
            },
        },
    },
    warning: Warning {
        base: Pair {
            color: Color {
                r: 0.93333334,
                g: 0.83137256,
                b: 0.62352943,
                a: 1.0,
            },
            text: Color {
                r: 0.22866622,
                g: 0.19940197,
                b: 0.13974795,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.7484128,
                g: 0.66753554,
                b: 0.5116121,
                a: 1.0,
            },
            text: Color {
                r: 0.17559129,
                g: 0.15237835,
                b: 0.10762603,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.8046392,
                g: 0.70527357,
                b: 0.50157595,
                a: 1.0,
            },
            text: Color {
                r: 0.1917291,
                g: 0.16320974,
                b: 0.1047455,
                a: 1.0,
            },
        },
    },
    danger: Danger {
        base: Pair {
            color: Color {
                r: 0.92941177,
                g: 0.5294118,
                b: 0.5882353,
                a: 1.0,
            },
            text: Color {
                r: 0.22754064,
                g: 0.1127348,
                b: 0.12961802,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.7452683,
                g: 0.42818365,
                b: 0.48443586,
                a: 1.0,
            },
            text: Color {
                r: 0.17468879,
                g: 0.08368083,
                b: 0.09982603,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.8285706,
                g: 0.37952936,
                b: 0.4585895,
                a: 1.0,
            },
            text: Color {
                r: 0.19859776,
                g: 0.06971633,
                b: 0.09240774,
                a: 1.0,
            },
        },
    },
    is_dark: true,
};

pub(super) const CATPPUCCIN_MOCHA: Extended = Extended {
    background: Background {
        base: Pair {
            color: Color {
                r: 0.11764706,
                g: 0.11764706,
                b: 0.18039216,
                a: 1.0,
            },
            text: Color {
                r: 0.8039216,
                g: 0.8392157,
                b: 0.95686275,
                a: 1.0,
            },
        },
        weakest: Pair {
            color: Color {
                r: 0.1439859,
                g: 0.14344451,
                b: 0.22407404,
                a: 1.0,
            },
            text: Color {
                r: 0.8039216,
                g: 0.8392157,
                b: 0.95686275,
                a: 1.0,
            },
        },
        weaker: Pair {
            color: Color {
                r: 0.18026662,
                g: 0.17880756,
                b: 0.2844154,
                a: 1.0,
            },
            text: Color {
                r: 0.8039216,
                g: 0.8392157,
                b: 0.95686275,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.20827365,
                g: 0.2060059,
                b: 0.3311083,
                a: 1.0,
            },
            text: Color {
                r: 0.8039216,
                g: 0.8392157,
                b: 0.95686275,
                a: 1.0,
            },
        },
        neutral: Pair {
            color: Color {
                r: 0.23209575,
                g: 0.22908726,
                b: 0.3708887,
                a: 1.0,
            },
            text: Color {
                r: 0.8039216,
                g: 0.8392157,
                b: 0.95686275,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.25633147,
                g: 0.25252914,
                b: 0.41141325,
                a: 1.0,
            },
            text: Color {
                r: 0.8039216,
                g: 0.8392157,
                b: 0.95686275,
                a: 1.0,
            },
        },
        stronger: Pair {
            color: Color {
                r: 0.28096083,
                g: 0.27631605,
                b: 0.45264405,
                a: 1.0,
            },
            text: Color {
                r: 0.8039216,
                g: 0.8392157,
                b: 0.95686275,
                a: 1.0,
            },
        },
        strongest: Pair {
            color: Color {
                r: 0.30596495,
                g: 0.3004345,
                b: 0.49454677,
                a: 1.0,
            },
            text: Color {
                r: 0.9233367,
                g: 0.96759075,
                b: 0.99999994,
                a: 1.0,
            },
        },
    },
    primary: Primary {
        base: Pair {
            color: Color {
                r: 0.5372549,
                g: 0.7058824,
                b: 0.98039216,
                a: 1.0,
            },
            text: Color {
                r: 0.11498589,
                g: 0.16338444,
                b: 0.24217281,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.43054205,
                g: 0.5648406,
                b: 0.78849626,
                a: 1.0,
            },
            text: Color {
                r: 0.084357716,
                g: 0.122903384,
                b: 0.18709585,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.38736326,
                g: 0.57928765,
                b: 0.8944284,
                a: 1.0,
            },
            text: Color {
                r: 0.07196476,
                g: 0.1270499,
                b: 0.21749991,
                a: 1.0,
            },
        },
    },
    secondary: Secondary {
        base: Pair {
            color: Color {
                r: 0.46502042,
                g: 0.4768684,
                b: 0.6247111,
                a: 1.0,
            },
            text: Color {
                r: 0.09425353,
                g: 0.09765407,
                b: 0.1400871,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.4245019,
                g: 0.43980595,
                b: 0.53966683,
                a: 1.0,
            },
            text: Color {
                r: 0.9810963,
                g: 0.9813623,
                b: 0.9833903,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.5207537,
                g: 0.5278944,
                b: 0.73816735,
                a: 1.0,
            },
            text: Color {
                r: 0.11024978,
                g: 0.11229927,
                b: 0.1726507,
                a: 1.0,
            },
        },
    },
    success: Success {
        base: Pair {
            color: Color {
                r: 0.6509804,
                g: 0.8901961,
                b: 0.6313726,
                a: 1.0,
            },
            text: Color {
                r: 0.14762679,
                g: 0.2162852,
                b: 0.14199907,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.5209929,
                g: 0.71256036,
                b: 0.5114247,
                a: 1.0,
            },
            text: Color {
                r: 0.110318445,
                g: 0.16530111,
                b: 0.107572235,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.5280582,
                g: 0.7620151,
                b: 0.509856,
                a: 1.0,
            },
            text: Color {
                r: 0.1123463,
                g: 0.17949536,
                b: 0.107122,
                a: 1.0,
            },
        },
    },
    warning: Warning {
        base: Pair {
            color: Color {
                r: 0.9764706,
                g: 0.8862745,
                b: 0.6862745,
                a: 1.0,
            },
            text: Color {
                r: 0.24104723,
                g: 0.21515962,
                b: 0.15775672,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.7818849,
                g: 0.7094113,
                b: 0.55463743,
                a: 1.0,
            },
            text: Color {
                r: 0.1851983,
                g: 0.1643973,
                b: 0.11997492,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.84671986,
                g: 0.7586863,
                b: 0.56285167,
                a: 1.0,
            },
            text: Color {
                r: 0.20380688,
                g: 0.17853996,
                b: 0.122332536,
                a: 1.0,
            },
        },
    },
    danger: Danger {
        base: Pair {
            color: Color {
                r: 0.9529412,
                g: 0.54509807,
                b: 0.65882355,
                a: 1.0,
            },
            text: Color {
                r: 0.23429397,
                g: 0.117236994,
                b: 0.14987788,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.7629699,
                g: 0.43675888,
                b: 0.5330052,
                a: 1.0,
            },
            text: Color {
                r: 0.17976943,
                g: 0.086142026,
                b: 0.113766156,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.81795007,
                g: 0.42427608,
                b: 0.5390033,
                a: 1.0,
            },
            text: Color {
                r: 0.19554952,
                g: 0.082559295,
                b: 0.1154877,
                a: 1.0,
            },
        },
    },
    is_dark: true,
};

pub(super) const TOKYO_NIGHT: Extended = Extended {
    background: Background {
        base: Pair {
            color: Color {
                r: 0.101960786,
                g: 0.105882354,
                b: 0.14901961,
                a: 1.0,
            },
            text: Color {
                r: 0.6039216,
                g: 0.64705884,
                b: 0.80784315,
                a: 1.0,
            },
        },
        weakest: Pair {
            color: Color {
                r: 0.12743694,
                g: 0.1322707,
                b: 0.18857202,
                a: 1.0,
            },
            text: Color {
                r: 0.6039216,
                g: 0.64705884,
                b: 0.80784315,
                a: 1.0,
            },
        },
        weaker: Pair {
            color: Color {
                r: 0.16256467,
                g: 0.1685853,
                b: 0.24329975,
                a: 1.0,
            },
            text: Color {
                r: 0.7120719,
                g: 0.7680329,
                b: 0.979677,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.18970394,
                g: 0.19660169,
                b: 0.28570196,
                a: 1.0,
            },
            text: Color {
                r: 0.7120719,
                g: 0.7680329,
                b: 0.979677,
                a: 1.0,
            },
        },
        neutral: Pair {
            color: Color {
                r: 0.21280047,
                g: 0.22042441,
                b: 0.32185492,
                a: 1.0,
            },
            text: Color {
                r: 0.7120719,
                g: 0.7680329,
                b: 0.979677,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.23630854,
                g: 0.2446563,
                b: 0.35870606,
                a: 1.0,
            },
            text: Color {
                r: 0.82339716,
                g: 0.89255947,
                b: 0.99999994,
                a: 1.0,
            },
        },
        stronger: Pair {
            color: Color {
                r: 0.26020718,
                g: 0.2692783,
                b: 0.3962183,
                a: 1.0,
            },
            text: Color {
                r: 0.82339716,
                g: 0.89255947,
                b: 0.99999994,
                a: 1.0,
            },
        },
        strongest: Pair {
            color: Color {
                r: 0.2844781,
                g: 0.29427272,
                b: 0.43435887,
                a: 1.0,
            },
            text: Color {
                r: 0.82339716,
                g: 0.89255947,
                b: 0.99999994,
                a: 1.0,
            },
        },
    },
    primary: Primary {
        base: Pair {
            color: Color {
                r: 0.16470589,
                g: 0.7647059,
                b: 0.87058824,
                a: 1.0,
            },
            text: Color {
                r: 0.014957075,
                g: 0.18026766,
                b: 0.21065748,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.1429353,
                g: 0.6112356,
                b: 0.69862264,
                a: 1.0,
            },
            text: Color {
                r: 0.011643471,
                g: 0.13621944,
                b: 0.16130081,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.0,
                g: 0.6390617,
                b: 0.74274313,
                a: 1.0,
            },
            text: Color {
                r: 0.0,
                g: 0.14420593,
                b: 0.17396402,
                a: 1.0,
            },
        },
    },
    secondary: Secondary {
        base: Pair {
            color: Color {
                r: 0.37691268,
                g: 0.398186,
                b: 0.5371269,
                a: 1.0,
            },
            text: Color {
                r: 0.9803422,
                g: 0.98066586,
                b: 0.9833322,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.3293442,
                g: 0.35069707,
                b: 0.45718217,
                a: 1.0,
            },
            text: Color {
                r: 0.97969574,
                g: 0.979973,
                b: 0.98167855,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.44006026,
                g: 0.4616571,
                b: 0.6433263,
                a: 1.0,
            },
            text: Color {
                r: 0.087089576,
                g: 0.093288206,
                b: 0.14542994,
                a: 1.0,
            },
        },
    },
    success: Success {
        base: Pair {
            color: Color {
                r: 0.61960787,
                g: 0.80784315,
                b: 0.41568628,
                a: 1.0,
            },
            text: Color {
                r: 0.13862237,
                g: 0.19264871,
                b: 0.0800939,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.49482298,
                g: 0.6458491,
                b: 0.33930415,
                a: 1.0,
            },
            text: Color {
                r: 0.10280729,
                g: 0.14615402,
                b: 0.058171093,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.50001603,
                g: 0.6814528,
                b: 0.29018497,
                a: 1.0,
            },
            text: Color {
                r: 0.104297765,
                g: 0.15637282,
                b: 0.044073164,
                a: 1.0,
            },
        },
    },
    warning: Warning {
        base: Pair {
            color: Color {
                r: 0.8784314,
                g: 0.6862745,
                b: 0.40784314,
                a: 1.0,
            },
            text: Color {
                r: 0.21290857,
                g: 0.15775672,
                b: 0.077842794,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.70237255,
                g: 0.54839313,
                b: 0.33328027,
                a: 1.0,
            },
            text: Color {
                r: 0.16237706,
                g: 0.118182726,
                b: 0.05644215,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.77640045,
                g: 0.5534258,
                b: 0.1889875,
                a: 1.0,
            },
            text: Color {
                r: 0.18362418,
                g: 0.119627155,
                b: 0.019235736,
                a: 1.0,
            },
        },
    },
    danger: Danger {
        base: Pair {
            color: Color {
                r: 0.96862745,
                g: 0.4627451,
                b: 0.5568628,
                a: 1.0,
            },
            text: Color {
                r: 0.23879614,
                g: 0.09360046,
                b: 0.12061363,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.77492684,
                g: 0.37043577,
                b: 0.4492677,
                a: 1.0,
            },
            text: Color {
                r: 0.18320122,
                g: 0.06710633,
                b: 0.08973225,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.83050126,
                g: 0.3390899,
                b: 0.44051325,
                a: 1.0,
            },
            text: Color {
                r: 0.19915187,
                g: 0.058109604,
                b: 0.0872196,
                a: 1.0,
            },
        },
    },
    is_dark: true,
};

pub(super) const TOKYO_NIGHT_STORM: Extended = Extended {
    background: Background {
        base: Pair {
            color: Color {
                r: 0.14117648,
                g: 0.15686275,
                b: 0.23137255,
                a: 1.0,
            },
            text: Color {
                r: 0.7120719,
                g: 0.7680329,
                b: 0.979677,
                a: 1.0,
            },
        },
        weakest: Pair {
            color: Color {
                r: 0.16550395,
                g: 0.18451601,
                b: 0.27727148,
                a: 1.0,
            },
            text: Color {
                r: 0.7120719,
                g: 0.7680329,
                b: 0.979677,
                a: 1.0,
            },
        },
        weaker: Pair {
            color: Color {
                r: 0.19882557,
                g: 0.22230756,
                b: 0.34040612,
                a: 1.0,
            },
            text: Color {
                r: 0.7120719,
                g: 0.7680329,
                b: 0.979677,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.22443333,
                g: 0.25129995,
                b: 0.3890967,
                a: 1.0,
            },
            text: Color {
                r: 0.82339716,
                g: 0.89255947,
                b: 0.99999994,
                a: 1.0,
            },
        },
        neutral: Pair {
            color: Color {
                r: 0.24615142,
                g: 0.27586198,
                b: 0.4304898,
                a: 1.0,
            },
            text: Color {
                r: 0.82339716,
                g: 0.89255947,
                b: 0.99999994,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.26819643,
                g: 0.30077365,
                b: 0.47258675,
                a: 1.0,
            },
            text: Color {
                r: 0.82339716,
                g: 0.89255947,
                b: 0.99999994,
                a: 1.0,
            },
        },
        stronger: Pair {
            color: Color {
                r: 0.29055455,
                g: 0.32602134,
                b: 0.5153545,
                a: 1.0,
            },
            text: Color {
                r: 0.97924453,
                g: 0.9796544,
                b: 0.9828488,
                a: 1.0,
            },
        },
        strongest: Pair {
            color: Color {
                r: 0.31321305,
                g: 0.35159275,
                b: 0.55876386,
                a: 1.0,
            },
            text: Color {
                r: 0.9794999,
                g: 0.97998506,
                b: 0.98383754,
                a: 1.0,
            },
        },
    },
    primary: Primary {
        base: Pair {
            color: Color {
                r: 0.16470589,
                g: 0.7647059,
                b: 0.87058824,
                a: 1.0,
            },
            text: Color {
                r: 0.014957075,
                g: 0.18026766,
                b: 0.21065748,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.15573442,
                g: 0.6146563,
                b: 0.70543724,
                a: 1.0,
            },
            text: Color {
                r: 0.013532928,
                g: 0.13720122,
                b: 0.1632567,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.0,
                g: 0.6390617,
                b: 0.74274313,
                a: 1.0,
            },
            text: Color {
                r: 0.0,
                g: 0.14420593,
                b: 0.17396402,
                a: 1.0,
            },
        },
    },
    secondary: Secondary {
        base: Pair {
            color: Color {
                r: 0.3938381,
                g: 0.43198547,
                b: 0.6192314,
                a: 1.0,
            },
            text: Color {
                r: 0.9805979,
                g: 0.98122495,
                b: 0.9853843,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.34514755,
                g: 0.37554738,
                b: 0.5103276,
                a: 1.0,
            },
            text: Color {
                r: 0.97989887,
                g: 0.9803223,
                b: 0.9827408,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.45494032,
                g: 0.5024201,
                b: 0.75289387,
                a: 1.0,
            },
            text: Color {
                r: 0.09136038,
                g: 0.10498779,
                b: 0.17687744,
                a: 1.0,
            },
        },
    },
    success: Success {
        base: Pair {
            color: Color {
                r: 0.61960787,
                g: 0.80784315,
                b: 0.41568628,
                a: 1.0,
            },
            text: Color {
                r: 0.13862237,
                g: 0.19264871,
                b: 0.0800939,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.49801177,
                g: 0.64903694,
                b: 0.35580218,
                a: 1.0,
            },
            text: Color {
                r: 0.10372252,
                g: 0.14706898,
                b: 0.06290627,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.50001603,
                g: 0.6814528,
                b: 0.29018497,
                a: 1.0,
            },
            text: Color {
                r: 0.104297765,
                g: 0.15637282,
                b: 0.044073164,
                a: 1.0,
            },
        },
    },
    warning: Warning {
        base: Pair {
            color: Color {
                r: 0.8784314,
                g: 0.6862745,
                b: 0.40784314,
                a: 1.0,
            },
            text: Color {
                r: 0.21290857,
                g: 0.15775672,
                b: 0.077842794,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.70441353,
                g: 0.55231905,
                b: 0.35012,
                a: 1.0,
            },
            text: Color {
                r: 0.16296288,
                g: 0.11930951,
                b: 0.061275408,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.77640045,
                g: 0.5534258,
                b: 0.1889875,
                a: 1.0,
            },
            text: Color {
                r: 0.18362418,
                g: 0.119627155,
                b: 0.019235736,
                a: 1.0,
            },
        },
    },
    danger: Danger {
        base: Pair {
            color: Color {
                r: 0.96862745,
                g: 0.4627451,
                b: 0.5568628,
                a: 1.0,
            },
            text: Color {
                r: 0.23879614,
                g: 0.09360046,
                b: 0.12061363,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.77672315,
                g: 0.37680158,
                b: 0.46110827,
                a: 1.0,
            },
            text: Color {
                r: 0.1837168,
                g: 0.06893341,
                b: 0.093130656,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.83050126,
                g: 0.3390899,
                b: 0.44051325,
                a: 1.0,
            },
            text: Color {
                r: 0.19915187,
                g: 0.058109604,
                b: 0.0872196,
                a: 1.0,
            },
        },
    },
    is_dark: true,
};

pub(super) const TOKYO_NIGHT_LIGHT: Extended = Extended {
    background: Background {
        base: Pair {
            color: Color {
                r: 0.8352941,
                g: 0.8392157,
                b: 0.85882354,
                a: 1.0,
            },
            text: Color {
                r: 0.22172955,
                g: 0.2417874,
                b: 0.3609984,
                a: 1.0,
            },
        },
        weakest: Pair {
            color: Color {
                r: 0.79312545,
                g: 0.8002887,
                b: 0.83653647,
                a: 1.0,
            },
            text: Color {
                r: 0.22172955,
                g: 0.2417874,
                b: 0.3609984,
                a: 1.0,
            },
        },
        weaker: Pair {
            color: Color {
                r: 0.73758656,
                g: 0.74881727,
                b: 0.8066868,
                a: 1.0,
            },
            text: Color {
                r: 0.1178099,
                g: 0.13312632,
                b: 0.28871512,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.6964687,
                g: 0.71053964,
                b: 0.78419554,
                a: 1.0,
            },
            text: Color {
                r: 0.1178099,
                g: 0.13312632,
                b: 0.28871512,
                a: 1.0,
            },
        },
        neutral: Pair {
            color: Color {
                r: 0.66256994,
                g: 0.6788562,
                b: 0.7653821,
                a: 1.0,
            },
            text: Color {
                r: 0.1178099,
                g: 0.13312632,
                b: 0.28871512,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.6290164,
                g: 0.6473684,
                b: 0.7465019,
                a: 1.0,
            },
            text: Color {
                r: 0.1178099,
                g: 0.13312632,
                b: 0.28871512,
                a: 1.0,
            },
        },
        stronger: Pair {
            color: Color {
                r: 0.5958203,
                g: 0.61607623,
                b: 0.72755283,
                a: 1.0,
            },
            text: Color {
                r: 0.13179502,
                g: 0.13760877,
                b: 0.16960418,
                a: 1.0,
            },
        },
        strongest: Pair {
            color: Color {
                r: 0.56299657,
                g: 0.58497864,
                b: 0.7085327,
                a: 1.0,
            },
            text: Color {
                r: 0.122374125,
                g: 0.1286833,
                b: 0.16414514,
                a: 1.0,
            },
        },
    },
    primary: Primary {
        base: Pair {
            color: Color {
                r: 0.08627451,
                g: 0.40392157,
                b: 0.45882353,
                a: 1.0,
            },
            text: Color {
                r: 0.97787315,
                g: 0.9807568,
                b: 0.9817092,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.55730647,
                g: 0.6264993,
                b: 0.65769124,
                a: 1.0,
            },
            text: Color {
                r: 0.12074097,
                g: 0.14060032,
                b: 0.14955288,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.0,
                g: 0.5356,
                b: 0.6188891,
                a: 1.0,
            },
            text: Color {
                r: 0.0,
                g: 0.1145109,
                b: 0.13841608,
                a: 1.0,
            },
        },
    },
    secondary: Secondary {
        base: Pair {
            color: Color {
                r: 0.48839283,
                g: 0.5081617,
                b: 0.61680263,
                a: 1.0,
            },
            text: Color {
                r: 0.10096174,
                g: 0.10663571,
                b: 0.13781726,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.58649373,
                g: 0.6002027,
                b: 0.6717462,
                a: 1.0,
            },
            text: Color {
                r: 0.12911814,
                g: 0.13305283,
                b: 0.15358686,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.39993498,
                g: 0.4228655,
                b: 0.5624356,
                a: 1.0,
            },
            text: Color {
                r: 0.9806934,
                g: 0.98106855,
                b: 0.98392576,
                a: 1.0,
            },
        },
    },
    success: Success {
        base: Pair {
            color: Color {
                r: 0.28235295,
                g: 0.36862746,
                b: 0.1882353,
                a: 1.0,
            },
            text: Color {
                r: 0.9791576,
                g: 0.98022205,
                b: 0.9783606,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.58827883,
                g: 0.6148344,
                b: 0.5847927,
                a: 1.0,
            },
            text: Color {
                r: 0.12963048,
                g: 0.13725233,
                b: 0.12862992,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.36494166,
                g: 0.49518502,
                b: 0.21217266,
                a: 1.0,
            },
            text: Color {
                r: 0.9801696,
                g: 0.98242337,
                b: 0.9785295,
                a: 1.0,
            },
        },
    },
    warning: Warning {
        base: Pair {
            color: Color {
                r: 0.56078434,
                g: 0.36862746,
                b: 0.08235294,
                a: 1.0,
            },
            text: Color {
                r: 0.98388606,
                g: 0.98022205,
                b: 0.97786134,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.6879081,
                g: 0.6148344,
                b: 0.57292086,
                a: 1.0,
            },
            text: Color {
                r: 0.15822557,
                g: 0.13725233,
                b: 0.12522253,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.7379057,
                g: 0.45856756,
                b: 0.0,
                a: 1.0,
            },
            text: Color {
                r: 0.17257562,
                g: 0.09240145,
                b: 0.0,
                a: 1.0,
            },
        },
    },
    danger: Danger {
        base: Pair {
            color: Color {
                r: 0.54901963,
                g: 0.2627451,
                b: 0.31764707,
                a: 1.0,
            },
            text: Color {
                r: 0.9836069,
                g: 0.9789615,
                b: 0.97955257,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.6825254,
                g: 0.58618057,
                b: 0.61198896,
                a: 1.0,
            },
            text: Color {
                r: 0.15668064,
                g: 0.12902826,
                b: 0.13643566,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.7438895,
                g: 0.31582293,
                b: 0.40639454,
                a: 1.0,
            },
            text: Color {
                r: 0.9892202,
                g: 0.97953075,
                b: 0.9807965,
                a: 1.0,
            },
        },
    },
    is_dark: false,
};

pub(super) const KANAGAWA_WAVE: Extended = Extended {
    background: Background {
        base: Pair {
            color: Color {
                r: 0.12156863,
                g: 0.12156863,
                b: 0.15686275,
                a: 1.0,
            },
            text: Color {
                r: 0.8627451,
                g: 0.84313726,
                b: 0.7294118,
                a: 1.0,
            },
        },
        weakest: Pair {
            color: Color {
                r: 0.1487737,
                g: 0.14861897,
                b: 0.19389477,
                a: 1.0,
            },
            text: Color {
                r: 0.8627451,
                g: 0.84313726,
                b: 0.7294118,
                a: 1.0,
            },
        },
        weaker: Pair {
            color: Color {
                r: 0.18621576,
                g: 0.18580163,
                b: 0.24498889,
                a: 1.0,
            },
            text: Color {
                r: 0.8627451,
                g: 0.84313726,
                b: 0.7294118,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.21510154,
                g: 0.2144599,
                b: 0.28448695,
                a: 1.0,
            },
            text: Color {
                r: 0.8627451,
                g: 0.84313726,
                b: 0.7294118,
                a: 1.0,
            },
        },
        neutral: Pair {
            color: Color {
                r: 0.2396617,
                g: 0.2388128,
                b: 0.31811556,
                a: 1.0,
            },
            text: Color {
                r: 0.8627451,
                g: 0.84313726,
                b: 0.7294118,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.26464167,
                g: 0.2635711,
                b: 0.35235557,
                a: 1.0,
            },
            text: Color {
                r: 0.8627451,
                g: 0.84313726,
                b: 0.7294118,
                a: 1.0,
            },
        },
        stronger: Pair {
            color: Color {
                r: 0.29002124,
                g: 0.28871608,
                b: 0.38717607,
                a: 1.0,
            },
            text: Color {
                r: 0.9985052,
                g: 0.9735351,
                b: 0.82965595,
                a: 1.0,
            },
        },
        strongest: Pair {
            color: Color {
                r: 0.3157821,
                g: 0.3142309,
                b: 0.42254972,
                a: 1.0,
            },
            text: Color {
                r: 0.9985052,
                g: 0.9735351,
                b: 0.82965595,
                a: 1.0,
            },
        },
    },
    primary: Primary {
        base: Pair {
            color: Color {
                r: 0.49803922,
                g: 0.7058824,
                b: 0.7921569,
                a: 1.0,
            },
            text: Color {
                r: 0.10373039,
                g: 0.16338444,
                b: 0.1881465,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.39993,
                g: 0.5651068,
                b: 0.6365282,
                a: 1.0,
            },
            text: Color {
                r: 0.075571604,
                g: 0.1229798,
                b: 0.14347878,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.30670643,
                g: 0.59228826,
                b: 0.70291734,
                a: 1.0,
            },
            text: Color {
                r: 0.04881507,
                g: 0.13078126,
                b: 0.16253346,
                a: 1.0,
            },
        },
    },
    secondary: Secondary {
        base: Pair {
            color: Color {
                r: 0.493613,
                g: 0.48486143,
                b: 0.50380874,
                a: 1.0,
            },
            text: Color {
                r: 0.10246002,
                g: 0.099948175,
                b: 0.10538634,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.4535572,
                g: 0.44440264,
                b: 0.4246942,
                a: 1.0,
            },
            text: Color {
                r: 0.9816113,
                g: 0.98144454,
                b: 0.98109955,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.54915315,
                g: 0.54062295,
                b: 0.605624,
                a: 1.0,
            },
            text: Color {
                r: 0.118400864,
                g: 0.11595256,
                b: 0.1346088,
                a: 1.0,
            },
        },
    },
    success: Success {
        base: Pair {
            color: Color {
                r: 0.4627451,
                g: 0.5803922,
                b: 0.41568628,
                a: 1.0,
            },
            text: Color {
                r: 0.09360046,
                g: 0.1273669,
                b: 0.0800939,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.3721502,
                g: 0.46511853,
                b: 0.34058216,
                a: 1.0,
            },
            text: Color {
                r: 0.9802727,
                g: 0.98182803,
                b: 0.979839,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.32556087,
                g: 0.47234285,
                b: 0.2635817,
                a: 1.0,
            },
            text: Color {
                r: 0.97964865,
                g: 0.9819668,
                b: 0.9789695,
                a: 1.0,
            },
        },
    },
    warning: Warning {
        base: Pair {
            color: Color {
                r: 1.0,
                g: 0.61960787,
                b: 0.23137255,
                a: 1.0,
            },
            text: Color {
                r: 0.2478005,
                g: 0.13862237,
                b: 0.028252829,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.8009747,
                g: 0.49629676,
                b: 0.20513907,
                a: 1.0,
            },
            text: Color {
                r: 0.19067737,
                g: 0.10323029,
                b: 0.02243469,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.86488354,
                g: 0.49548894,
                b: 0.0,
                a: 1.0,
            },
            text: Color {
                r: 0.20902014,
                g: 0.10299844,
                b: 0.0,
                a: 1.0,
            },
        },
    },
    danger: Danger {
        base: Pair {
            color: Color {
                r: 0.7647059,
                g: 0.2509804,
                b: 0.2627451,
                a: 1.0,
            },
            text: Color {
                r: 0.98994833,
                g: 0.9788516,
                b: 0.9789615,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.61215234,
                g: 0.20980534,
                b: 0.2270425,
                a: 1.0,
            },
            text: Color {
                r: 0.9985052,
                g: 0.9735351,
                b: 0.82965595,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.9992508,
                g: 0.24422789,
                b: 0.29165933,
                a: 1.0,
            },
            text: Color {
                r: 0.2475855,
                g: 0.03139291,
                b: 0.044496328,
                a: 1.0,
            },
        },
    },
    is_dark: true,
};

pub(super) const KANAGAWA_DRAGON: Extended = Extended {
    background: Background {
        base: Pair {
            color: Color {
                r: 0.09411765,
                g: 0.08627451,
                b: 0.08627451,
                a: 1.0,
            },
            text: Color {
                r: 0.77254903,
                g: 0.7882353,
                b: 0.77254903,
                a: 1.0,
            },
        },
        weakest: Pair {
            color: Color {
                r: 0.12309038,
                g: 0.11258154,
                b: 0.11258664,
                a: 1.0,
            },
            text: Color {
                r: 0.77254903,
                g: 0.7882353,
                b: 0.77254903,
                a: 1.0,
            },
        },
        weaker: Pair {
            color: Color {
                r: 0.16321957,
                g: 0.1489732,
                b: 0.14898711,
                a: 1.0,
            },
            text: Color {
                r: 0.77254903,
                g: 0.7882353,
                b: 0.77254903,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.19433233,
                g: 0.17716101,
                b: 0.17718282,
                a: 1.0,
            },
            text: Color {
                r: 0.77254903,
                g: 0.7882353,
                b: 0.77254903,
                a: 1.0,
            },
        },
        neutral: Pair {
            color: Color {
                r: 0.22086993,
                g: 0.20118952,
                b: 0.20121843,
                a: 1.0,
            },
            text: Color {
                r: 0.77254903,
                g: 0.7882353,
                b: 0.77254903,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.24792773,
                g: 0.22567755,
                b: 0.22571403,
                a: 1.0,
            },
            text: Color {
                r: 0.77254903,
                g: 0.7882353,
                b: 0.77254903,
                a: 1.0,
            },
        },
        stronger: Pair {
            color: Color {
                r: 0.2754772,
                g: 0.25060067,
                b: 0.25064504,
                a: 1.0,
            },
            text: Color {
                r: 0.77254903,
                g: 0.7882353,
                b: 0.77254903,
                a: 1.0,
            },
        },
        strongest: Pair {
            color: Color {
                r: 0.3034936,
                g: 0.275937,
                b: 0.27598983,
                a: 1.0,
            },
            text: Color {
                r: 0.89747506,
                g: 0.917498,
                b: 0.89747965,
                a: 1.0,
            },
        },
    },
    primary: Primary {
        base: Pair {
            color: Color {
                r: 0.13333334,
                g: 0.19607843,
                b: 0.28627452,
                a: 1.0,
            },
            text: Color {
                r: 0.77254903,
                g: 0.7882353,
                b: 0.77254903,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.11912515,
                g: 0.16148424,
                b: 0.22986594,
                a: 1.0,
            },
            text: Color {
                r: 0.77254903,
                g: 0.7882353,
                b: 0.77254903,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.18760884,
                g: 0.29846627,
                b: 0.45744717,
                a: 1.0,
            },
            text: Color {
                r: 0.89747506,
                g: 0.917498,
                b: 0.89747965,
                a: 1.0,
            },
        },
    },
    secondary: Secondary {
        base: Pair {
            color: Color {
                r: 0.45124042,
                g: 0.44463137,
                b: 0.4381534,
                a: 1.0,
            },
            text: Color {
                r: 0.98156875,
                g: 0.9814486,
                b: 0.9813331,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.40550768,
                g: 0.40718445,
                b: 0.39992598,
                a: 1.0,
            },
            text: Color {
                r: 0.9807822,
                g: 0.9808093,
                b: 0.9806933,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.51627296,
                g: 0.49865466,
                b: 0.49308658,
                a: 1.0,
            },
            text: Color {
                r: 0.10896375,
                g: 0.10390704,
                b: 0.10230892,
                a: 1.0,
            },
        },
    },
    success: Success {
        base: Pair {
            color: Color {
                r: 0.5411765,
                g: 0.6039216,
                b: 0.48235294,
                a: 1.0,
            },
            text: Color {
                r: 0.116111435,
                g: 0.1341202,
                b: 0.099228196,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.43165636,
                g: 0.48125023,
                b: 0.38418195,
                a: 1.0,
            },
            text: Color {
                r: 0.084677555,
                g: 0.098911725,
                b: 0.07105168,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.41045442,
                g: 0.4947415,
                b: 0.32588428,
                a: 1.0,
            },
            text: Color {
                r: 0.07859228,
                g: 0.10278391,
                b: 0.054319397,
                a: 1.0,
            },
        },
    },
    warning: Warning {
        base: Pair {
            color: Color {
                r: 1.0,
                g: 0.61960787,
                b: 0.23137255,
                a: 1.0,
            },
            text: Color {
                r: 0.2478005,
                g: 0.13862237,
                b: 0.028252829,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.7998975,
                g: 0.4938116,
                b: 0.18786958,
                a: 1.0,
            },
            text: Color {
                r: 0.19036818,
                g: 0.102517016,
                b: 0.019024886,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.86488354,
                g: 0.49548894,
                b: 0.0,
                a: 1.0,
            },
            text: Color {
                r: 0.20902014,
                g: 0.10299844,
                b: 0.0,
                a: 1.0,
            },
        },
    },
    danger: Danger {
        base: Pair {
            color: Color {
                r: 0.76862746,
                g: 0.45490196,
                b: 0.43137255,
                a: 1.0,
            },
            text: Color {
                r: 0.18139324,
                g: 0.091349356,
                b: 0.08459609,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.6137736,
                g: 0.36235777,
                b: 0.34369,
                a: 1.0,
            },
            text: Color {
                r: 0.98523635,
                g: 0.98013324,
                b: 0.9798797,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.6731187,
                g: 0.31215593,
                b: 0.29386285,
                a: 1.0,
            },
            text: Color {
                r: 0.9869335,
                g: 0.9794876,
                b: 0.9792804,
                a: 1.0,
            },
        },
    },
    is_dark: true,
};

pub(super) const KANAGAWA_LOTUS: Extended = Extended {
    background: Background {
        base: Pair {
            color: Color {
                r: 0.9490196,
                g: 0.9254902,
                b: 0.7372549,
                a: 1.0,
            },
            text: Color {
                r: 0.32941177,
                g: 0.32941177,
                b: 0.39215687,
                a: 1.0,
            },
        },
        weakest: Pair {
            color: Color {
                r: 0.9100419,
                g: 0.8865658,
                b: 0.699584,
                a: 1.0,
            },
            text: Color {
                r: 0.22146767,
                g: 0.21796733,
                b: 0.3222842,
                a: 1.0,
            },
        },
        weaker: Pair {
            color: Color {
                r: 0.8585625,
                g: 0.8351551,
                b: 0.6498694,
                a: 1.0,
            },
            text: Color {
                r: 0.22146767,
                g: 0.21796733,
                b: 0.3222842,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.8203318,
                g: 0.79697365,
                b: 0.6129771,
                a: 1.0,
            },
            text: Color {
                r: 0.22146767,
                g: 0.21796733,
                b: 0.3222842,
                a: 1.0,
            },
        },
        neutral: Pair {
            color: Color {
                r: 0.78872764,
                g: 0.7654087,
                b: 0.58249694,
                a: 1.0,
            },
            text: Color {
                r: 0.22146767,
                g: 0.21796733,
                b: 0.3222842,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.7573608,
                g: 0.7340791,
                b: 0.55226034,
                a: 1.0,
            },
            text: Color {
                r: 0.12430631,
                g: 0.10980982,
                b: 0.25067163,
                a: 1.0,
            },
        },
        stronger: Pair {
            color: Color {
                r: 0.72623676,
                g: 0.7029905,
                b: 0.5222709,
                a: 1.0,
            },
            text: Color {
                r: 0.12430631,
                g: 0.10980982,
                b: 0.25067163,
                a: 1.0,
            },
        },
        strongest: Pair {
            color: Color {
                r: 0.6953615,
                g: 0.67214805,
                b: 0.49253243,
                a: 1.0,
            },
            text: Color {
                r: 0.12430631,
                g: 0.10980982,
                b: 0.25067163,
                a: 1.0,
            },
        },
    },
    primary: Primary {
        base: Pair {
            color: Color {
                r: 0.3019608,
                g: 0.4117647,
                b: 0.60784316,
                a: 1.0,
            },
            text: Color {
                r: 0.9793703,
                g: 0.9808838,
                b: 0.98507756,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.664958,
                g: 0.6801781,
                b: 0.6635482,
                a: 1.0,
            },
            text: Color {
                r: 0.12430631,
                g: 0.10980982,
                b: 0.25067163,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.36549458,
                g: 0.52351344,
                b: 0.80822796,
                a: 1.0,
            },
            text: Color {
                r: 0.06568814,
                g: 0.11104188,
                b: 0.19275916,
                a: 1.0,
            },
        },
    },
    secondary: Secondary {
        base: Pair {
            color: Color {
                r: 0.58410555,
                g: 0.5667147,
                b: 0.45568484,
                a: 1.0,
            },
            text: Color {
                r: 0.12843272,
                g: 0.12344127,
                b: 0.09157408,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.679086,
                g: 0.66118497,
                b: 0.53839695,
                a: 1.0,
            },
            text: Color {
                r: 0.12430631,
                g: 0.10980982,
                b: 0.25067163,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.4947356,
                g: 0.47804874,
                b: 0.3826461,
                a: 1.0,
            },
            text: Color {
                r: 0.10278221,
                g: 0.097992845,
                b: 0.07061089,
                a: 1.0,
            },
        },
    },
    success: Success {
        base: Pair {
            color: Color {
                r: 0.43529412,
                g: 0.5372549,
                b: 0.30588236,
                a: 1.0,
            },
            text: Color {
                r: 0.08572165,
                g: 0.11498589,
                b: 0.048578553,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.70179284,
                g: 0.7258016,
                b: 0.5339945,
                a: 1.0,
            },
            text: Color {
                r: 0.12430631,
                g: 0.10980982,
                b: 0.25067163,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.52937835,
                g: 0.6701391,
                b: 0.34199658,
                a: 1.0,
            },
            text: Color {
                r: 0.12430631,
                g: 0.10980982,
                b: 0.25067163,
                a: 1.0,
            },
        },
    },
    warning: Warning {
        base: Pair {
            color: Color {
                r: 0.9137255,
                g: 0.5411765,
                b: 0.0,
                a: 1.0,
            },
            text: Color {
                r: 0.12430631,
                g: 0.10980982,
                b: 0.25067163,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.92805624,
                g: 0.72740465,
                b: 0.48582482,
                a: 1.0,
            },
            text: Color {
                r: 0.22146767,
                g: 0.21796733,
                b: 0.3222842,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.7804345,
                g: 0.4186383,
                b: 0.0,
                a: 1.0,
            },
            text: Color {
                r: 0.184782,
                g: 0.08094116,
                b: 0.0,
                a: 1.0,
            },
        },
    },
    danger: Danger {
        base: Pair {
            color: Color {
                r: 0.78431374,
                g: 0.2509804,
                b: 0.3254902,
                a: 1.0,
            },
            text: Color {
                r: 0.9906576,
                g: 0.9788516,
                b: 0.97964793,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.85523474,
                g: 0.63923836,
                b: 0.5401027,
                a: 1.0,
            },
            text: Color {
                r: 0.12430631,
                g: 0.10980982,
                b: 0.25067163,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.99999994,
                g: 0.23873812,
                b: 0.38202822,
                a: 1.0,
            },
            text: Color {
                r: 0.2478005,
                g: 0.030028343,
                b: 0.07043355,
                a: 1.0,
            },
        },
    },
    is_dark: false,
};

pub(super) const MOONFLY: Extended = Extended {
    background: Background {
        base: Pair {
            color: Color {
                r: 0.03137255,
                g: 0.03137255,
                b: 0.03137255,
                a: 1.0,
            },
            text: Color {
                r: 0.7411765,
                g: 0.7411765,
                b: 0.7411765,
                a: 1.0,
            },
        },
        weakest: Pair {
            color: Color {
                r: 0.05544859,
                g: 0.055448607,
                b: 0.055448577,
                a: 1.0,
            },
            text: Color {
                r: 0.7411765,
                g: 0.7411765,
                b: 0.7411765,
                a: 1.0,
            },
        },
        weaker: Pair {
            color: Color {
                r: 0.090003364,
                g: 0.090003364,
                b: 0.09000335,
                a: 1.0,
            },
            text: Color {
                r: 0.7411765,
                g: 0.7411765,
                b: 0.7411765,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.11707624,
                g: 0.117076226,
                b: 0.117076166,
                a: 1.0,
            },
            text: Color {
                r: 0.7411765,
                g: 0.7411765,
                b: 0.7411765,
                a: 1.0,
            },
        },
        neutral: Pair {
            color: Color {
                r: 0.1403144,
                g: 0.14031443,
                b: 0.14031437,
                a: 1.0,
            },
            text: Color {
                r: 0.7411765,
                g: 0.7411765,
                b: 0.7411765,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.16411999,
                g: 0.16412002,
                b: 0.16411996,
                a: 1.0,
            },
            text: Color {
                r: 0.7411765,
                g: 0.7411765,
                b: 0.7411765,
                a: 1.0,
            },
        },
        stronger: Pair {
            color: Color {
                r: 0.18845516,
                g: 0.1884552,
                b: 0.18845513,
                a: 1.0,
            },
            text: Color {
                r: 0.7411765,
                g: 0.7411765,
                b: 0.7411765,
                a: 1.0,
            },
        },
        strongest: Pair {
            color: Color {
                r: 0.21328735,
                g: 0.21328741,
                b: 0.21328732,
                a: 1.0,
            },
            text: Color {
                r: 0.7411765,
                g: 0.7411765,
                b: 0.7411765,
                a: 1.0,
            },
        },
    },
    primary: Primary {
        base: Pair {
            color: Color {
                r: 0.5019608,
                g: 0.627451,
                b: 1.0,
                a: 1.0,
            },
            text: Color {
                r: 0.10485595,
                g: 0.14087349,
                b: 0.2478005,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.39658514,
                g: 0.49767005,
                b: 0.7983126,
                a: 1.0,
            },
            text: Color {
                r: 0.07461158,
                g: 0.10362444,
                b: 0.1899133,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.38841903,
                g: 0.504631,
                b: 0.86585194,
                a: 1.0,
            },
            text: Color {
                r: 0.07226779,
                g: 0.10562233,
                b: 0.20929807,
                a: 1.0,
            },
        },
    },
    secondary: Secondary {
        base: Pair {
            color: Color {
                r: 0.3983197,
                g: 0.39831972,
                b: 0.3983197,
                a: 1.0,
            },
            text: Color {
                r: 0.9806679,
                g: 0.9806679,
                b: 0.9806679,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.36886084,
                g: 0.36886084,
                b: 0.3688608,
                a: 1.0,
            },
            text: Color {
                r: 0.99785405,
                g: 0.9978542,
                b: 0.9978537,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.44592482,
                g: 0.44592482,
                b: 0.44592476,
                a: 1.0,
            },
            text: Color {
                r: 0.98147196,
                g: 0.98147196,
                b: 0.98147196,
                a: 1.0,
            },
        },
    },
    success: Success {
        base: Pair {
            color: Color {
                r: 0.54901963,
                g: 0.78431374,
                b: 0.37254903,
                a: 1.0,
            },
            text: Color {
                r: 0.11836254,
                g: 0.18589541,
                b: 0.067712866,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.4344718,
                g: 0.62419397,
                b: 0.29260886,
                a: 1.0,
            },
            text: Color {
                r: 0.085485615,
                g: 0.13993865,
                b: 0.044768855,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.4301327,
                g: 0.6583203,
                b: 0.24449533,
                a: 1.0,
            },
            text: Color {
                r: 0.08424022,
                g: 0.14973342,
                b: 0.031460293,
                a: 1.0,
            },
        },
    },
    warning: Warning {
        base: Pair {
            color: Color {
                r: 0.8901961,
                g: 0.78039217,
                b: 0.5411765,
                a: 1.0,
            },
            text: Color {
                r: 0.2162852,
                g: 0.18476987,
                b: 0.116111435,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.70965564,
                g: 0.62102944,
                b: 0.4281554,
                a: 1.0,
            },
            text: Color {
                r: 0.16446745,
                g: 0.1390304,
                b: 0.08367271,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.76265657,
                g: 0.6556281,
                b: 0.42015523,
                a: 1.0,
            },
            text: Color {
                r: 0.17967948,
                g: 0.14896074,
                b: 0.08137656,
                a: 1.0,
            },
        },
    },
    danger: Danger {
        base: Pair {
            color: Color {
                r: 1.0,
                g: 0.32941177,
                b: 0.32941177,
                a: 1.0,
            },
            text: Color {
                r: 0.2478005,
                g: 0.05533185,
                b: 0.05533185,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.7983126,
                g: 0.2580647,
                b: 0.2580647,
                a: 1.0,
            },
            text: Color {
                r: 0.9911781,
                g: 0.9789172,
                b: 0.9789172,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.85669535,
                g: 0.17868257,
                b: 0.21160188,
                a: 1.0,
            },
            text: Color {
                r: 0.99347526,
                g: 0.9782992,
                b: 0.9785252,
                a: 1.0,
            },
        },
    },
    is_dark: true,
};

pub(super) const NIGHTFLY: Extended = Extended {
    background: Background {
        base: Pair {
            color: Color {
                r: 0.003921569,
                g: 0.08627451,
                b: 0.15294118,
                a: 1.0,
            },
            text: Color {
                r: 0.7411765,
                g: 0.75686276,
                b: 0.7764706,
                a: 1.0,
            },
        },
        weakest: Pair {
            color: Color {
                r: 0.0,
                g: 0.11413064,
                b: 0.20552057,
                a: 1.0,
            },
            text: Color {
                r: 0.7411765,
                g: 0.75686276,
                b: 0.7764706,
                a: 1.0,
            },
        },
        weaker: Pair {
            color: Color {
                r: 0.0,
                g: 0.1523906,
                b: 0.27888656,
                a: 1.0,
            },
            text: Color {
                r: 0.7411765,
                g: 0.75686276,
                b: 0.7764706,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.0,
                g: 0.18187958,
                b: 0.33609203,
                a: 1.0,
            },
            text: Color {
                r: 0.7411765,
                g: 0.75686276,
                b: 0.7764706,
                a: 1.0,
            },
        },
        neutral: Pair {
            color: Color {
                r: 0.0,
                g: 0.20694548,
                b: 0.38505983,
                a: 1.0,
            },
            text: Color {
                r: 0.7411765,
                g: 0.75686276,
                b: 0.7764706,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.0,
                g: 0.23243836,
                b: 0.4351236,
                a: 1.0,
            },
            text: Color {
                r: 0.7411765,
                g: 0.75686276,
                b: 0.7764706,
                a: 1.0,
            },
        },
        stronger: Pair {
            color: Color {
                r: 0.0,
                g: 0.2583403,
                b: 0.48621696,
                a: 1.0,
            },
            text: Color {
                r: 0.864256,
                g: 0.88439816,
                b: 0.9095692,
                a: 1.0,
            },
        },
        strongest: Pair {
            color: Color {
                r: 0.0,
                g: 0.28463522,
                b: 0.5382821,
                a: 1.0,
            },
            text: Color {
                r: 0.864256,
                g: 0.88439816,
                b: 0.9095692,
                a: 1.0,
            },
        },
    },
    primary: Primary {
        base: Pair {
            color: Color {
                r: 0.50980395,
                g: 0.6666667,
                b: 1.0,
                a: 1.0,
            },
            text: Color {
                r: 0.10710705,
                g: 0.15212896,
                b: 0.2478005,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.40169334,
                g: 0.53153193,
                b: 0.8025246,
                a: 1.0,
            },
            text: Color {
                r: 0.07607772,
                g: 0.113343306,
                b: 0.1911222,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.3942011,
                g: 0.5434149,
                b: 0.86643994,
                a: 1.0,
            },
            text: Color {
                r: 0.073927335,
                g: 0.11675388,
                b: 0.20946684,
                a: 1.0,
            },
        },
    },
    secondary: Secondary {
        base: Pair {
            color: Color {
                r: 0.35216635,
                g: 0.4357857,
                b: 0.59600437,
                a: 1.0,
            },
            text: Color {
                r: 0.9799928,
                g: 0.98129135,
                b: 0.9847664,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.35216635,
                g: 0.3942077,
                b: 0.4694674,
                a: 1.0,
            },
            text: Color {
                r: 0.9799928,
                g: 0.98060364,
                b: 0.98191124,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.35216635,
                g: 0.49486268,
                b: 0.7596143,
                a: 1.0,
            },
            text: Color {
                r: 0.061862737,
                g: 0.10281869,
                b: 0.1788063,
                a: 1.0,
            },
        },
    },
    success: Success {
        base: Pair {
            color: Color {
                r: 0.6313726,
                g: 0.8039216,
                b: 0.36862746,
                a: 1.0,
            },
            text: Color {
                r: 0.14199907,
                g: 0.19152313,
                b: 0.06658732,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.499914,
                g: 0.64177895,
                b: 0.304079,
                a: 1.0,
            },
            text: Color {
                r: 0.1042685,
                g: 0.14498582,
                b: 0.04806097,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.512027,
                g: 0.6774719,
                b: 0.23608953,
                a: 1.0,
            },
            text: Color {
                r: 0.1077451,
                g: 0.15523022,
                b: 0.02938261,
                a: 1.0,
            },
        },
    },
    warning: Warning {
        base: Pair {
            color: Color {
                r: 0.8901961,
                g: 0.81960785,
                b: 0.5411765,
                a: 1.0,
            },
            text: Color {
                r: 0.2162852,
                g: 0.19602531,
                b: 0.116111435,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.7090691,
                g: 0.654395,
                b: 0.43740296,
                a: 1.0,
            },
            text: Color {
                r: 0.1642991,
                g: 0.1486068,
                b: 0.086326905,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.7630993,
                g: 0.6936275,
                b: 0.41884342,
                a: 1.0,
            },
            text: Color {
                r: 0.17980656,
                g: 0.15986711,
                b: 0.08100004,
                a: 1.0,
            },
        },
    },
    danger: Danger {
        base: Pair {
            color: Color {
                r: 0.9882353,
                g: 0.31764707,
                b: 0.30588236,
                a: 1.0,
            },
            text: Color {
                r: 0.2444239,
                g: 0.051955193,
                b: 0.048578553,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.7883016,
                g: 0.25421265,
                b: 0.25724924,
                a: 1.0,
            },
            text: Color {
                r: 0.99080473,
                g: 0.9788813,
                b: 0.97890955,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.8450614,
                g: 0.16352612,
                b: 0.18599495,
                a: 1.0,
            },
            text: Color {
                r: 0.99300104,
                g: 0.97820896,
                b: 0.97834593,
                a: 1.0,
            },
        },
    },
    is_dark: true,
};

pub(super) const OXOCARBON: Extended = Extended {
    background: Background {
        base: Pair {
            color: Color {
                r: 0.13725491,
                g: 0.13725491,
                b: 0.13725491,
                a: 1.0,
            },
            text: Color {
                r: 0.8156863,
                g: 0.8156863,
                b: 0.8156863,
                a: 1.0,
            },
        },
        weakest: Pair {
            color: Color {
                r: 0.16580093,
                g: 0.16580093,
                b: 0.16580093,
                a: 1.0,
            },
            text: Color {
                r: 0.8156863,
                g: 0.8156863,
                b: 0.8156863,
                a: 1.0,
            },
        },
        weaker: Pair {
            color: Color {
                r: 0.20503369,
                g: 0.20503372,
                b: 0.20503369,
                a: 1.0,
            },
            text: Color {
                r: 0.8156863,
                g: 0.8156863,
                b: 0.8156863,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.23526761,
                g: 0.23526764,
                b: 0.23526761,
                a: 1.0,
            },
            text: Color {
                r: 0.8156863,
                g: 0.8156863,
                b: 0.8156863,
                a: 1.0,
            },
        },
        neutral: Pair {
            color: Color {
                r: 0.26095632,
                g: 0.26095635,
                b: 0.26095632,
                a: 1.0,
            },
            text: Color {
                r: 0.8156863,
                g: 0.8156863,
                b: 0.8156863,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.28706998,
                g: 0.28706998,
                b: 0.28706995,
                a: 1.0,
            },
            text: Color {
                r: 0.94439125,
                g: 0.9443914,
                b: 0.944391,
                a: 1.0,
            },
        },
        stronger: Pair {
            color: Color {
                r: 0.31358877,
                g: 0.31358877,
                b: 0.31358877,
                a: 1.0,
            },
            text: Color {
                r: 0.94439125,
                g: 0.9443914,
                b: 0.944391,
                a: 1.0,
            },
        },
        strongest: Pair {
            color: Color {
                r: 0.3404951,
                g: 0.3404949,
                b: 0.34049493,
                a: 1.0,
            },
            text: Color {
                r: 0.94439125,
                g: 0.9443914,
                b: 0.944391,
                a: 1.0,
            },
        },
    },
    primary: Primary {
        base: Pair {
            color: Color {
                r: 0.0,
                g: 0.7058824,
                b: 1.0,
                a: 1.0,
            },
            text: Color {
                r: 0.0,
                g: 0.16338444,
                b: 0.2478005,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.07624086,
                g: 0.5662542,
                b: 0.80170596,
                a: 1.0,
            },
            text: Color {
                r: 0.0043430254,
                g: 0.12330911,
                b: 0.19088721,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.0,
                g: 0.5800618,
                b: 0.86627203,
                a: 1.0,
            },
            text: Color {
                r: 0.0,
                g: 0.12727207,
                b: 0.20941865,
                a: 1.0,
            },
        },
    },
    secondary: Secondary {
        base: Pair {
            color: Color {
                r: 0.48686355,
                g: 0.48686343,
                b: 0.48686343,
                a: 1.0,
            },
            text: Color {
                r: 0.10052281,
                g: 0.10052278,
                b: 0.10052278,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.4395499,
                g: 0.4395499,
                b: 0.4395499,
                a: 1.0,
            },
            text: Color {
                r: 0.98135775,
                g: 0.98135775,
                b: 0.98135775,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.5504741,
                g: 0.5504741,
                b: 0.5504741,
                a: 1.0,
            },
            text: Color {
                r: 0.118779995,
                g: 0.118779995,
                b: 0.118779995,
                a: 1.0,
            },
        },
    },
    success: Success {
        base: Pair {
            color: Color {
                r: 0.0,
                g: 0.75686276,
                b: 0.3529412,
                a: 1.0,
            },
            text: Color {
                r: 0.0,
                g: 0.17801657,
                b: 0.06208513,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.07624086,
                g: 0.6069244,
                b: 0.28933302,
                a: 1.0,
            },
            text: Color {
                r: 0.0043430254,
                g: 0.13498205,
                b: 0.04382865,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.0,
                g: 0.63012207,
                b: 0.22954836,
                a: 1.0,
            },
            text: Color {
                r: 0.0,
                g: 0.14164013,
                b: 0.027822832,
                a: 1.0,
            },
        },
    },
    warning: Warning {
        base: Pair {
            color: Color {
                r: 0.74509805,
                g: 0.58431375,
                b: 1.0,
                a: 1.0,
            },
            text: Color {
                r: 0.17463994,
                g: 0.12849247,
                b: 0.2478005,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.5975319,
                g: 0.46968758,
                b: 0.80170596,
                a: 1.0,
            },
            text: Color {
                r: 0.13228628,
                g: 0.09559306,
                b: 0.19088721,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.62324005,
                g: 0.46228558,
                b: 0.8663351,
                a: 1.0,
            },
            text: Color {
                r: 0.13966489,
                g: 0.093468584,
                b: 0.20943674,
                a: 1.0,
            },
        },
    },
    danger: Danger {
        base: Pair {
            color: Color {
                r: 0.9647059,
                g: 0.1764706,
                b: 0.05882353,
                a: 1.0,
            },
            text: Color {
                r: 0.2376706,
                g: 0.01695183,
                b: 0.003085912,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.77337086,
                g: 0.16197103,
                b: 0.09716929,
                a: 1.0,
            },
            text: Color {
                r: 0.990259,
                g: 0.97820014,
                b: 0.9779087,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.81930697,
                g: 0.0,
                b: 0.0,
                a: 1.0,
            },
            text: Color {
                r: 0.9919804,
                g: 0.9776915,
                b: 0.9776915,
                a: 1.0,
            },
        },
    },
    is_dark: true,
};

pub(super) const FERRA: Extended = Extended {
    background: Background {
        base: Pair {
            color: Color {
                r: 0.16862746,
                g: 0.16078432,
                b: 0.1764706,
                a: 1.0,
            },
            text: Color {
                r: 0.99607843,
                g: 0.8039216,
                b: 0.69803923,
                a: 1.0,
            },
        },
        weakest: Pair {
            color: Color {
                r: 0.19893146,
                g: 0.18918249,
                b: 0.20865342,
                a: 1.0,
            },
            text: Color {
                r: 0.99607843,
                g: 0.8039216,
                b: 0.69803923,
                a: 1.0,
            },
        },
        weaker: Pair {
            color: Color {
                r: 0.24048224,
                g: 0.22808942,
                b: 0.25280413,
                a: 1.0,
            },
            text: Color {
                r: 0.99607843,
                g: 0.8039216,
                b: 0.69803923,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.27244154,
                g: 0.25799617,
                b: 0.28677842,
                a: 1.0,
            },
            text: Color {
                r: 0.99607843,
                g: 0.8039216,
                b: 0.69803923,
                a: 1.0,
            },
        },
        neutral: Pair {
            color: Color {
                r: 0.29956257,
                g: 0.28336447,
                b: 0.31561762,
                a: 1.0,
            },
            text: Color {
                r: 0.99607843,
                g: 0.8039216,
                b: 0.69803923,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.32710487,
                g: 0.3091186,
                b: 0.34491208,
                a: 1.0,
            },
            text: Color {
                r: 0.99999994,
                g: 0.92099017,
                b: 0.7873953,
                a: 1.0,
            },
        },
        stronger: Pair {
            color: Color {
                r: 0.35505044,
                g: 0.33524173,
                b: 0.37464145,
                a: 1.0,
            },
            text: Color {
                r: 0.99999994,
                g: 0.92099017,
                b: 0.7873953,
                a: 1.0,
            },
        },
        strongest: Pair {
            color: Color {
                r: 0.3833821,
                g: 0.36171925,
                b: 0.40478754,
                a: 1.0,
            },
            text: Color {
                r: 0.9804384,
                g: 0.9801243,
                b: 0.98077065,
                a: 1.0,
            },
        },
    },
    primary: Primary {
        base: Pair {
            color: Color {
                r: 0.81960785,
                g: 0.81960785,
                b: 0.8784314,
                a: 1.0,
            },
            text: Color {
                r: 0.19602531,
                g: 0.19602531,
                b: 0.21290857,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.65931606,
                g: 0.6587136,
                b: 0.7068041,
                a: 1.0,
            },
            text: Color {
                r: 0.15001923,
                g: 0.14984632,
                b: 0.163649,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.68959284,
                g: 0.6882203,
                b: 0.8002764,
                a: 1.0,
            },
            text: Color {
                r: 0.15870911,
                g: 0.15831518,
                b: 0.19047692,
                a: 1.0,
            },
        },
    },
    secondary: Secondary {
        base: Pair {
            color: Color {
                r: 0.5797628,
                g: 0.49361676,
                b: 0.48231864,
                a: 1.0,
            },
            text: Color {
                r: 0.1271863,
                g: 0.10246109,
                b: 0.09921836,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.5336131,
                g: 0.44348386,
                b: 0.4135042,
                a: 1.0,
            },
            text: Color {
                r: 0.11394062,
                g: 0.0880722,
                b: 0.0794676,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.64190423,
                g: 0.5588204,
                b: 0.5682328,
                a: 1.0,
            },
            text: Color {
                r: 0.1450218,
                g: 0.121175505,
                b: 0.12387698,
                a: 1.0,
            },
        },
    },
    success: Success {
        base: Pair {
            color: Color {
                r: 0.69411767,
                g: 0.7137255,
                b: 0.58431375,
                a: 1.0,
            },
            text: Color {
                r: 0.1600078,
                g: 0.16563553,
                b: 0.12849247,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.55964327,
                g: 0.5744544,
                b: 0.47407234,
                a: 1.0,
            },
            text: Color {
                r: 0.12141166,
                g: 0.12566268,
                b: 0.09685155,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.57233983,
                g: 0.597246,
                b: 0.41330042,
                a: 1.0,
            },
            text: Color {
                r: 0.12505579,
                g: 0.1322042,
                b: 0.07940913,
                a: 1.0,
            },
        },
    },
    warning: Warning {
        base: Pair {
            color: Color {
                r: 0.9607843,
                g: 0.84313726,
                b: 0.43137255,
                a: 1.0,
            },
            text: Color {
                r: 0.23654503,
                g: 0.20277861,
                b: 0.08459609,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.7720435,
                g: 0.67748713,
                b: 0.35593593,
                a: 1.0,
            },
            text: Color {
                r: 0.18237367,
                g: 0.1552346,
                b: 0.062944666,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.8316059,
                g: 0.7157218,
                b: 0.29749987,
                a: 1.0,
            },
            text: Color {
                r: 0.19946894,
                g: 0.1662085,
                b: 0.04617265,
                a: 1.0,
            },
        },
    },
    danger: Danger {
        base: Pair {
            color: Color {
                r: 0.8784314,
                g: 0.41960785,
                b: 0.45882353,
                a: 1.0,
            },
            text: Color {
                r: 0.21290857,
                g: 0.08121944,
                b: 0.0924749,
                a: 1.0,
            },
        },
        weak: Pair {
            color: Color {
                r: 0.7062258,
                g: 0.34424013,
                b: 0.3768682,
                a: 1.0,
            },
            text: Color {
                r: 0.9879672,
                g: 0.97988695,
                b: 0.9803416,
                a: 1.0,
            },
        },
        strong: Pair {
            color: Color {
                r: 0.7742808,
                g: 0.26081198,
                b: 0.32808688,
                a: 1.0,
            },
            text: Color {
                r: 0.9902919,
                g: 0.97894305,
                b: 0.97968,
                a: 1.0,
            },
        },
    },
    is_dark: true,
};


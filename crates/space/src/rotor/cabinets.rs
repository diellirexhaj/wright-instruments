//! Boxes with turning things in them. Lengths in metres, from the axis of the rotor.

pub struct Cab {
    pub name: &'static str,
    /// Half width and half depth of the box.
    pub half: (f32, f32),
    /// How far from the axis the sound comes out: horn, drum.
    pub arm: (f32, f32),
    /// Without a horn everything goes through the lower rotor.
    pub horn: bool,
    /// How many times a turn it opens: a fan has blades.
    pub blades: f32,
    /// Two bells on the horn as Hz, dB, Q, and where it ends.
    pub voice: [(f32, f32, f32); 2],
    pub top: f32,
    /// The lower speaker: its hill and its end.
    pub belly: (f32, f32, f32),
    pub end: f32,
    pub low: f32,
    /// How much sharper than usual it throws the sound.
    pub beam: f32,
    /// Strength of what the walls throw back.
    pub walls: f32,
    /// Usual border between drum and horn, and loudness of the horn in dB.
    pub cross: f32,
    pub balance: f32,
    /// Evens out how much of the sound the lower rotor hides, in dB.
    pub louder: f32,
    /// Colour of the boards, and whether they are wood, cloth or steel (0, 1, 2).
    pub skin: (u32, u8),
}

const TALL: Cab = Cab {
    name: "Tall walnut",
    half: (0.36, 0.25),
    arm: (0.17, 0.13),
    horn: true,
    blades: 1.0,
    voice: [(1700.0, 3.5, 1.1), (3300.0, 2.5, 1.8)],
    top: 6800.0,
    belly: (110.0, 2.5, 1.0),
    end: 3000.0,
    low: 42.0,
    beam: 1.0,
    walls: 0.55,
    cross: 800.0,
    balance: 0.0,
    louder: 0.0,
    skin: (0x6b3d22, 0),
};

pub const CABS: [Cab; 10] = [
    TALL,
    Cab {
        name: "Low walnut",
        half: (0.36, 0.26),
        voice: [(1250.0, 5.0, 1.0), (2600.0, 3.5, 1.5)],
        top: 5200.0,
        belly: (165.0, 4.5, 1.0),
        walls: 0.70,
        balance: -1.0,
        skin: (0x7a4a2c, 0),
        ..TALL
    },
    Cab {
        name: "Open back, studio",
        half: (0.36, 0.40),
        voice: [(2100.0, 3.0, 1.0), (4200.0, 3.0, 1.6)],
        top: 9000.0,
        belly: (90.0, 1.5, 0.9),
        beam: 1.25,
        walls: 0.28,
        balance: 1.0,
        skin: (0x8f6238, 0),
        ..TALL
    },
    Cab {
        name: "Large stage box",
        half: (0.52, 0.38),
        arm: (0.26, 0.19),
        voice: [(1300.0, 4.5, 1.0), (3700.0, 3.5, 1.4)],
        top: 8200.0,
        belly: (75.0, 4.0, 1.0),
        low: 34.0,
        beam: 1.3,
        walls: 0.5,
        skin: (0x2b2827, 1),
        ..TALL
    },
    Cab {
        name: "Guitar wheel",
        half: (0.30, 0.20),
        arm: (0.17, 0.16),
        horn: false,
        voice: [(1000.0, 0.0, 1.0), (1000.0, 0.0, 1.0)],
        belly: (2100.0, 4.0, 0.9),
        end: 5200.0,
        low: 80.0,
        beam: 1.2,
        walls: 0.45,
        louder: 2.5,
        skin: (0x54483a, 1),
        ..TALL
    },
    Cab {
        name: "Only the drum",
        half: (0.34, 0.26),
        arm: (0.17, 0.17),
        horn: false,
        voice: [(1000.0, 0.0, 1.0), (1000.0, 0.0, 1.0)],
        belly: (320.0, 3.0, 0.8),
        end: 2600.0,
        low: 45.0,
        beam: 0.8,
        walls: 0.6,
        skin: (0x5a3520, 0),
        ..TALL
    },
    Cab {
        name: "Two small horns",
        half: (0.22, 0.18),
        arm: (0.10, 0.08),
        voice: [(2400.0, 5.0, 1.3), (5200.0, 3.0, 1.8)],
        top: 9500.0,
        belly: (190.0, 3.5, 1.2),
        low: 95.0,
        beam: 1.1,
        walls: 0.65,
        cross: 1100.0,
        balance: 1.5,
        skin: (0x9a6c3e, 0),
        ..TALL
    },
    Cab {
        name: "Church chest",
        half: (0.90, 0.60),
        arm: (0.30, 0.26),
        voice: [(900.0, 4.0, 0.9), (2300.0, 2.0, 1.2)],
        top: 4600.0,
        belly: (95.0, 4.0, 0.9),
        low: 30.0,
        beam: 0.8,
        walls: 0.85,
        cross: 600.0,
        balance: -1.5,
        skin: (0x46291a, 0),
        ..TALL
    },
    Cab {
        name: "Steel locker",
        half: (0.24, 0.26),
        arm: (0.13, 0.11),
        voice: [(2700.0, 7.0, 2.4), (4100.0, 6.0, 3.0)],
        top: 8800.0,
        belly: (230.0, 7.0, 2.2),
        low: 70.0,
        beam: 0.9,
        walls: 1.0,
        skin: (0x5f6e69, 2),
        ..TALL
    },
    Cab {
        name: "Room fan",
        half: (0.80, 0.80),
        arm: (0.05, 0.05),
        horn: false,
        blades: 3.0,
        voice: [(1000.0, 0.0, 1.0), (1000.0, 0.0, 1.0)],
        belly: (1300.0, 3.0, 0.9),
        end: 6500.0,
        low: 160.0,
        beam: 1.6,
        walls: 0.15,
        louder: 7.0,
        skin: (0x9c988c, 2),
        ..TALL
    },
];

pub const NAMES: &[&str] = &{
    let mut out = [""; CABS.len()];
    let mut k = 0;
    while k < CABS.len() {
        out[k] = CABS[k].name;
        k += 1;
    }
    out
};

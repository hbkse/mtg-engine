use crate::helpers::*;
use crate::ids::AKROMAS_WILL;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Akroma's Will: Choose one. If you control a commander as you cast this spell, you may choose both instead.
// • Creatures you control gain flying, vigilance, and double strike until end of turn.
// • Creatures you control gain lifelink, indestructible, and protection from each color until end of turn.
pub fn card() -> CardDefinition {
    let yours = || Objects::Matching(creatures_you_control());
    // Rule 702.16h: from each color, one filter matching any color.
    let every_color = Color::ALL
        .iter()
        .fold(ObjectFilter::in_zone(FilterZone::Any), |f, c| f.color(*c));
    CardDefinition::instant(AKROMAS_WILL, "Akroma's Will", "{3}{W}")
        .modal(vec![
            (
                vec![],
                Effect::seq(vec![
                    Effect::gain_keyword(yours(), Keyword::Flying),
                    Effect::gain_keyword(yours(), Keyword::Vigilance),
                    Effect::gain_keyword(yours(), Keyword::DoubleStrike),
                ]),
            ),
            (
                vec![],
                Effect::seq(vec![
                    Effect::gain_keyword(yours(), Keyword::Lifelink),
                    Effect::gain_keyword(yours(), Keyword::Indestructible),
                    Effect::gain_ability(yours(), Ability::ProtectionFrom(every_color)),
                ]),
            ),
        ])
        // Rules 700.2d / 601.2b: judged as the modes are chosen.
        .choosing_more_if(
            control_at_least(ObjectFilter::permanent().commander(), 1),
            1,
            2,
        )
}

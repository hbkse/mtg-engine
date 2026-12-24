use crate::helpers::*;
use crate::ids::MICHIKOS_REIGN_OF_TRUTH_PORTRAIT_OF_MICHIKO;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Michiko's Reign of Truth: (As this Saga enters and after your draw step, add a lore counter.)
// I, II — Target creature gets +1/+1 until end of turn for each artifact and/or enchantment you control.
// III — Exile this Saga, then return it to the battlefield transformed under your control.
// // Portrait of Michiko: This creature gets +1/+1 for each artifact and/or enchantment you control.
pub fn card() -> CardDefinition {
    let per_permanent = || count(artifact_or_enchantment().you_control());
    CardDefinition::saga(
        MICHIKOS_REIGN_OF_TRUTH_PORTRAIT_OF_MICHIKO,
        "Michiko's Reign of Truth",
        "{1}{W}",
    )
    .with_ability(
        Ability::chapter(
            &[1, 2],
            vec![TargetSpec::creature()],
            Effect::Pump {
                what: Objects::Target(0),
                power: per_permanent(),
                toughness: per_permanent(),
            },
        )
        .with_text("I, II — Target creature gets +1/+1 until end of turn for each artifact and/or enchantment you control."),
    )
    .with_ability(
        // Rule 712.11a: it returns with its back face up.
        Ability::chapter(
            &[3],
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::This).named("exiled"),
                Effect::PutOntoBattlefieldTransformed(Objects::named("exiled")),
            ]),
        )
        .with_text("III — Exile this Saga, then return it to the battlefield transformed under your control."),
    )
    .with_back_face(
        CardDefinition::creature(
            MICHIKOS_REIGN_OF_TRUTH_PORTRAIT_OF_MICHIKO,
            "Portrait of Michiko",
            "",
            &["Human", "Noble"],
            0,
            0,
        )
        .also_type(CardType::Enchantment)
        .with_color_indicator(&[Color::White])
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: per_permanent(),
            toughness: per_permanent(),
        })),
    )
}

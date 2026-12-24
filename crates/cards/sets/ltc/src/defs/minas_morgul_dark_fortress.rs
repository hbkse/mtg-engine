use crate::helpers::*;
use crate::ids::MINAS_MORGUL_DARK_FORTRESS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, ForAsLongAs, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Minas Morgul, Dark Fortress: Minas Morgul enters tapped.
// {T}: Add {B}.
// {3}{B}, {T}: Put a shadow counter on target creature. For as long as that creature has a shadow counter on it, it's a Wraith in addition to its other types.
pub fn card() -> CardDefinition {
    CardDefinition::land(MINAS_MORGUL_DARK_FORTRESS, "Minas Morgul, Dark Fortress")
        .legendary()
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(ManaType::Black))
        .with_ability(
            Ability::activated(
                vec![mana("{3}{B}"), Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    put_counters(Objects::Target(0), named("shadow"), 1),
                    // Rule 611.2b: for as long as it has a shadow counter.
                    Effect::ForAsLongAs {
                        condition: ForAsLongAs::Matches {
                            what: Objects::Target(0),
                            filter: ObjectFilter::permanent().with_counter(named("shadow")),
                        },
                        effect: Box::new(Effect::Continuous {
                            what: Objects::Target(0),
                            kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                                add_subtypes: vec!["Wraith".to_string()],
                                ..Default::default()
                            }),
                            until_end_of_turn: true,
                        }),
                    },
                ]),
            )
            .with_text("{3}{B}, {T}: Put a shadow counter on target creature. For as long as that creature has a shadow counter on it, it's a Wraith in addition to its other types."),
        )
}

use crate::helpers::*;
use crate::ids::XATHRID_GORGON;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Restriction};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Xathrid Gorgon: Deathtouch. {2}{B}, {T}: Put a petrification counter on
// target creature. It gains defender and becomes a colorless artifact in
// addition to its other types. Its activated abilities can't be activated.
pub fn card() -> CardDefinition {
    // Rule 611.2a: effects from a resolved ability without a duration last
    // indefinitely.
    CardDefinition::creature(
        XATHRID_GORGON,
        "Xathrid Gorgon",
        "{5}{B}",
        &["Gorgon"],
        3,
        6,
    )
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::activated(
            vec![mana("{2}{B}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::PutCounters {
                    on: Objects::Target(0),
                    counter: CounterKind::Named("petrification".into()),
                    count: Amount::Fixed(1),
                },
                Effect::Continuous {
                    what: Objects::Target(0),
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Artifact],
                        set_colors: Some(vec![]),
                        add_abilities: vec![Ability::Keyword(Keyword::Defender)],
                        ..Default::default()
                    }),
                    until_end_of_turn: false,
                },
                Effect::for_the_rest_of_the_game(Effect::restrict(
                    Objects::Target(0),
                    Restriction::abilities_cant_be_activated(),
                )),
            ]),
        )
        .with_text("{2}{B}, {T}: Put a petrification counter on target creature. It gains defender and becomes a colorless artifact in addition to its other types. Its activated abilities can't be activated."),
    )
}

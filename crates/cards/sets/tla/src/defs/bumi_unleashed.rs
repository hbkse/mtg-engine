use crate::ids::BUMI_UNLEASHED;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Bumi, Unleashed: Trample
// When Bumi enters, earthbend 4.
// Whenever Bumi deals combat damage to a player, untap all lands you control. After this phase, there is an additional combat phase. Only land creatures can attack during that combat phase.
pub fn card() -> CardDefinition {
    let lands = || ObjectFilter::permanent().with_type(CardType::Land);
    CardDefinition::creature(
        BUMI_UNLEASHED,
        "Bumi, Unleashed",
        "{3}{R}{G}",
        &["Human", "Noble", "Ally"],
        5,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(lands()).you_control()],
            Effect::earthbend(0, 4),
        )
        .with_text("When Bumi enters, earthbend 4."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::seq(vec![
                Effect::Untap(Objects::Matching(lands().you_control())),
                // Rules 500.8 / 508.1c.
                Effect::AdditionalCombatPhase {
                    // A land and a creature (not "land or creature").
                    only: Some(
                        ObjectFilter::creature().with(Predicate::Type(vec![CardType::Land])),
                    ),
                },
            ]),
        )
        .with_text("Whenever Bumi deals combat damage to a player, untap all lands you control. After this phase, there is an additional combat phase. Only land creatures can attack during that combat phase."),
    )
}

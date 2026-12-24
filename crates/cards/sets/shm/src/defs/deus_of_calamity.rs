use crate::ids::DEUS_OF_CALAMITY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::*;

// Deus of Calamity: Trample
// Whenever this creature deals 6 or more damage to an opponent, destroy target land that player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEUS_OF_CALAMITY,
        "Deus of Calamity",
        "{R/G}{R/G}{R/G}{R/G}{R/G}",
        &["Spirit", "Avatar"],
        6,
        6,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            // Rule 120.2: one damage event of 6 or more to that player, from
            // any kind of damage.
            Trigger::On(
                EventFilter::new(EventKind::DamageDealt)
                    .source(ObjectFilter::attached_self())
                    .by(Who::Opponent)
                    .with(EventPredicate::AmountAtLeast(6)),
            ),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .opponent_controls(),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("Whenever this creature deals 6 or more damage to an opponent, destroy target land that player controls."),
    )
}

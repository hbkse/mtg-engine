use crate::ids::HARSH_MENTOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::*;

// Harsh Mentor: Whenever an opponent activates an ability of an artifact, creature, or land on the battlefield, if it isn't a mana ability, this creature deals 2 damage to that player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HARSH_MENTOR, "Harsh Mentor", "{1}{R}", &["Human", "Cleric"], 2, 2)
    .with_ability(
        // Rule 602.2a; mana abilities record no activation event.
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::AbilityActivated)
                    .by(Who::Opponent)
                    .source(ObjectFilter::permanent().any_type(&[
                        CardType::Artifact,
                        CardType::Creature,
                        CardType::Land,
                    ])),
            ),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::Triggering),
                amount: Amount::Fixed(2),
            },
        )
        .with_text("Whenever an opponent activates an ability of an artifact, creature, or land on the battlefield, if it isn't a mana ability, this creature deals 2 damage to that player."),
    )
}

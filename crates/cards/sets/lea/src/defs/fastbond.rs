use crate::ids::FASTBOND;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, Window};

// Fastbond: You may play any number of lands on each of your turns.
// Whenever you play a land, if it wasn't the first land you played this turn, this enchantment deals 1 damage to you.
pub fn card() -> CardDefinition {
    let land_played = || EventFilter::new(EventKind::LandPlayed).by(Who::You);
    CardDefinition::enchantment(FASTBOND, "Fastbond", "{G}")
        // Rule 305.2.
        .with_ability(Ability::Static(StaticAbility::AnyNumberOfLands))
        .with_ability(
            // Rule 603.4: the land just played counts among this turn's.
            Ability::triggered_if(
                Trigger::On(land_played()),
                Condition::AmountAtLeast {
                    amount: Amount::CountEvents {
                        event: land_played(),
                        window: Window::ThisTurn,
                    },
                    n: 2,
                },
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::Controller),
                    amount: Amount::Fixed(1),
                },
            )
            .with_text("Whenever you play a land, if it wasn't the first land you played this turn, this enchantment deals 1 damage to you."),
        )
}

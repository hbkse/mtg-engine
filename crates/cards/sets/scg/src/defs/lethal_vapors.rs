use crate::helpers::*;
use crate::ids::LETHAL_VAPORS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Lethal Vapors: Whenever a creature enters, destroy it.
// {0}: Destroy this enchantment. You skip your next turn. Any player may activate this ability.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LETHAL_VAPORS, "Lethal Vapors", "{2}{B}{B}")
        .with_ability(
            Ability::triggered(
                Trigger::enters(ObjectFilter::creature()),
                vec![],
                Effect::Destroy(Objects::Triggering),
            )
            .with_text("Whenever a creature enters, destroy it."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{0}")],
                vec![],
                Effect::seq(vec![
                    Effect::Destroy(Objects::This),
                    Effect::SkipTurns {
                        player: PlayerRef::Controller,
                        count: Amount::Fixed(1),
                    },
                ]),
            )
            .activated_by(Activator::AnyPlayer)
            .with_text("{0}: Destroy this enchantment. You skip your next turn. Any player may activate this ability."),
        )
}

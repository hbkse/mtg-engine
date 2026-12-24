use crate::helpers::*;
use crate::ids::MADDENING_HEX;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventPredicate};
use mtg_engine_core::target::ControllerFilter;

// Maddening Hex: Enchant player
// Whenever enchanted player casts a noncreature spell, roll a d6. This Aura deals damage to that player equal to the result. Then attach this Aura to another one of your opponents chosen at random.
pub fn card() -> CardDefinition {
    CardDefinition::aura_enchanting_player(
        MADDENING_HEX,
        "Maddening Hex",
        "{1}{R}{R}",
        ControllerFilter::Any,
    )
    .with_subtypes(&["Aura", "Curse"])
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::cast(Who::Any, noncreature_spell())
                    .with(EventPredicate::PlayerIs(PlayerRef::EnchantedPlayer)),
            ),
            vec![],
            Effect::seq(vec![
                Effect::roll_die(6, vec![]).named("result"),
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::Triggering),
                    amount: Amount::named("result"),
                },
                Effect::attach_to_another_random_opponent(Objects::This),
            ]),
        )
        .with_text("Whenever enchanted player casts a noncreature spell, roll a d6. This Aura deals damage to that player equal to the result. Then attach this Aura to another one of your opponents chosen at random."),
    )
}

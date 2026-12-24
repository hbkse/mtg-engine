use crate::helpers::*;
use crate::ids::KEDEREKT_PARASITE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Kederekt Parasite: Whenever an opponent draws a card, if you control a red permanent, you may have this creature deal 1 damage to that player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KEDEREKT_PARASITE,
        "Kederekt Parasite",
        "{B}",
        &["Horror"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::draws(Who::Opponent, None),
            you_control_one(ObjectFilter::permanent().color(Color::Red)),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::Triggering),
                    amount: Amount::Fixed(1),
                }),
            },
        )
        .with_text("Whenever an opponent draws a card, if you control a red permanent, you may have this creature deal 1 damage to that player."),
    )
}

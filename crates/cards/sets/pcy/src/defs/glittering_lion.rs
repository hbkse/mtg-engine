use crate::helpers::*;
use crate::ids::GLITTERING_LION;
use mtg_engine_core::ability::{Ability, Activator, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Glittering Lion: Prevent all damage that would be dealt to this creature.
// {3}: Until end of turn, this creature loses "Prevent all damage that would be dealt to this creature." Any player may activate this ability.
pub fn card() -> CardDefinition {
    let shield = Ability::Static(StaticAbility::Prevent {
        combat: None,
        to: Some(ObjectFilter::attached_self()),
        to_player: None,
        from: None,
        amount: Default::default(),
        then: None,
    });
    CardDefinition::creature(GLITTERING_LION, "Glittering Lion", "{2}{W}", &["Cat"], 2, 2)
        .with_ability(shield.clone())
        .with_ability(
            // Rules 602.1b, 113.10b.
            Ability::activated(
                vec![mana("{3}")],
                vec![],
                Effect::lose_ability(Objects::This, shield),
            )
            .activated_by(Activator::AnyPlayer)
            .with_text("{3}: Until end of turn, this creature loses \"Prevent all damage that would be dealt to this creature.\" Any player may activate this ability."),
        )
}

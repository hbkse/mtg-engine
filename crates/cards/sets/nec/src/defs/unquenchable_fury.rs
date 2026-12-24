use crate::helpers::*;
use crate::ids::UNQUENCHABLE_FURY;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter};

// Unquenchable Fury: Enchant creature
// Enchanted creature has "Whenever this creature attacks, it deals X damage to defending player, where X is the number of cards in their hand."
// When this Aura is put into your graveyard from the battlefield, return it to your hand.
pub fn card() -> CardDefinition {
    let burn = Ability::when_attacks(Effect::DealDamage {
        from: Objects::This,
        to: DamageTo::Players(PlayerRef::DefendingPlayer),
        amount: count(ObjectFilter::card_in_hand().owned_by(ControllerFilter::DefendingPlayer)),
    })
    .with_text("Whenever this creature attacks, it deals X damage to defending player, where X is the number of cards in their hand.");
    CardDefinition::aura(UNQUENCHABLE_FURY,
        "Unquenchable Fury", "{2}{R}", ObjectFilter::creature())
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(burn),
    }))
    .with_ability(
        Ability::triggered(
            // "Your graveyard": only while you own it (rule 404.2).
            Trigger::put_into_graveyard_from(
                ObjectFilter::attached_self().you_own(),
                FilterZone::Battlefield,
            ),
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("When this Aura is put into your graveyard from the battlefield, return it to your hand."),
    )
}

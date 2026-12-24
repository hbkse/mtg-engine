use crate::helpers::*;
use crate::ids::AVATAR_DESTINY;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CharacteristicChanges, Effect, Objects, PlayerRef, Quantity,
};
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Avatar Destiny: Enchant creature you control
// Enchanted creature gets +1/+1 for each creature card in your graveyard and is an Avatar in addition to its other types.
// When enchanted creature dies, mill cards equal to its power. Return this card to its owner's hand and up to one creature card milled this way to the battlefield under your control.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        AVATAR_DESTINY,
        "Avatar Destiny",
        "{2}{G}{G}",
        ObjectFilter::creature().you_control(),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: count(creature_card_in_your_graveyard()),
        toughness: count(creature_card_in_your_graveyard()),
    }))
    .with_ability(becomes(CharacteristicChanges {
        add_subtypes: strings(&["Avatar"]),
        ..Default::default()
    }))
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::attached()),
            vec![],
            Effect::seq(vec![
                // Rule 608.2h: "its power" as the creature last existed on
                // the battlefield (the Aura's last known "enchanted
                // creature", rule 303.4).
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Quantity {
                        of: Objects::Attached,
                        what: Quantity::Power,
                    },
                }.named("milled"),
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::in_zone(FilterZone::Any)
                        .among(Objects::named("milled"))
                        .with_type(CardType::Creature),
                    count: Amount::Fixed(1),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: true,
                    together: vec![],
                }.named("chosen"),
                // Rules 400.7e, 603.6e: "this card" is the Aura card in its
                // owner's graveyard.
                Effect::ReturnToHand(Objects::This),
                Effect::PutOntoBattlefield {
                    what: Objects::named("chosen"),
                    owner_controls: false,
                    tapped: false,
                    counters: vec![],
                    under: Some(PlayerRef::Controller),
                    attached_to: None,
                },
            ]),
        )
        .with_text("When enchanted creature dies, mill cards equal to its power. Return this card to its owner's hand and up to one creature card milled this way to the battlefield under your control."),
    )
}

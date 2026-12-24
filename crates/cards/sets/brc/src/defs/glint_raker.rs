use crate::helpers::*;
use crate::ids::GLINT_RAKER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Aggregate, Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Glint Raker: Flying
// This creature gets +X/+0, where X is the greatest mana value among artifacts you control.
// Whenever this creature deals combat damage to a player, you may reveal that many cards from the top of your library. Put an artifact card revealed this way into your hand and the rest into your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GLINT_RAKER, "Glint Raker", "{3}{U}", &["Drake"], 1, 3)
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
    filter: ObjectFilter::attached_self(),
    power: Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::permanent().with_type(CardType::Artifact).you_control()),
        what: Aggregate::GreatestManaValue,
    },
    toughness: Amount::Fixed(0),
}))
.with_ability(Ability::triggered(
    Trigger::this_deals_combat_damage_to_player(),
    vec![],
    Effect::Optional { effect: Box::new(Effect::seq(vec![
        Effect::Reveal(Objects::TopOfLibrary { of: PlayerRef::Controller, count: Box::new(Amount::EventAmount) }),
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibraryAmount(Amount::EventAmount),
            filter: ObjectFilter::card_in_library().with_type(CardType::Artifact),
            min: 1,
            max: 1,
            destination: CardDestination::Hand,
            rest: RestDestination::Graveyard,
            together: vec![],
        },
    ])) },
).with_text("Whenever this creature deals combat damage to a player, you may reveal that many cards from the top of your library. Put an artifact card revealed this way into your hand and the rest into your graveyard."))
}

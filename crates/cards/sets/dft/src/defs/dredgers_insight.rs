use crate::helpers::*;
use crate::ids::DREDGERS_INSIGHT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType::*;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Dredger's Insight: Whenever one or more artifact and/or creature cards leave your graveyard, you gain 1 life.
// When this enchantment enters, mill four cards. You may put an artifact, creature, or land card from among the milled cards into your hand. (To mill four cards, put the top four cards of your library into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DREDGERS_INSIGHT, "Dredger's Insight", "{1}{G}")
        .with_ability(
            Ability::triggered(
                Trigger::OneOrMore(card_leaves_your_graveyard().object(
                    ObjectFilter::in_zone(FilterZone::Any).any_type(&[Artifact, Creature]),
                )),
                vec![],
                Effect::gain_life(1),
            )
            .with_text("Whenever one or more artifact and/or creature cards leave your graveyard, you gain 1 life."),
        )
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(4),
                }.named("milled"),
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Those(Objects::named("milled")),
                    filter: ObjectFilter::in_zone(FilterZone::Any)
                        .any_type(&[Artifact, Creature, Land]),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            ]))
            .with_text("When this enchantment enters, mill four cards. You may put an artifact, creature, or land card from among the milled cards into your hand."),
        )
}

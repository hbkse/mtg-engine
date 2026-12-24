use crate::ids::ANGRATHS_FURY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, DamageTo, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Angrath's Fury: Destroy target creature. Angrath's Fury deals 3 damage to target player or planeswalker. You may search your library and/or graveyard for a card named Angrath, Minotaur Pirate, reveal it, and put it into your hand. If you search your library this way, shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ANGRATHS_FURY, "Angrath's Fury", "{3}{B}{R}").spell(
        vec![
            TargetSpec::creature(),
            TargetSpec::player_or_planeswalker().separate_word(),
        ],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(1),
                amount: Amount::Fixed(3),
            },
            Effect::Optional {
                effect: Box::new(Effect::search_and_or(
                    vec![CardSource::Library, CardSource::Graveyard],
                    |from| Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from,
                        filter: ObjectFilter::in_zone(FilterZone::Any)
                            .named("Angrath, Minotaur Pirate"),
                        min: 0,
                        max: 1,
                        destination: CardDestination::Hand,
                        rest: RestDestination::ShuffleLibrary,
                        together: vec![],
                    },
                )),
            },
        ]),
    )
}

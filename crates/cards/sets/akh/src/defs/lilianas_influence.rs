use crate::helpers::*;
use crate::ids::LILIANAS_INFLUENCE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Liliana's Influence: Put a -1/-1 counter on each creature you don't control. You may search your library and/or graveyard for a card named Liliana, Death Wielder, reveal it, and put it into your hand. If you search your library this way, shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LILIANAS_INFLUENCE, "Liliana's Influence", "{4}{B}{B}").spell(
        vec![],
        Effect::seq(vec![
            put_counters(
                Objects::Matching(opponents_creature()),
                CounterKind::MinusOneMinusOne,
                1,
            ),
            Effect::Optional {
                effect: Box::new(Effect::search_and_or(
                    vec![CardSource::Library, CardSource::Graveyard],
                    |from| Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from,
                        filter: ObjectFilter::in_zone(FilterZone::Any)
                            .named("Liliana, Death Wielder"),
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

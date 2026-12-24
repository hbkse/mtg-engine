use crate::helpers::*;
use crate::ids::THROUGH_THE_BREACH;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Through the Breach: You may put a creature card from your hand onto the battlefield. That creature gains haste. Sacrifice that creature at the beginning of the next end step.
// Splice onto Arcane {2}{R}{R}
pub fn card() -> CardDefinition {
    CardDefinition::instant(THROUGH_THE_BREACH, "Through the Breach", "{4}{R}")
        .with_subtypes(&["Arcane"])
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Controller),
                    filter: ObjectFilter::card_in_hand().with_type(CardType::Creature),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::Stay,
                    together: vec![],
                }
                .named("taken"),
                gains_keyword_indefinitely(Objects::named("taken"), Keyword::Haste),
                // Rule 701.21a: you can't sacrifice what you don't control.
                at_next_end_step(Effect::sacrifice(Objects::named("taken"))),
            ]),
        )
        .with_ability(Ability::splice_onto_arcane("{2}{R}{R}"))
}

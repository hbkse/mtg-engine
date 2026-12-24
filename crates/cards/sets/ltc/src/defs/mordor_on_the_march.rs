use crate::helpers::*;
use crate::ids::MORDOR_ON_THE_MARCH;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Mordor on the March: Exile a creature card from your graveyard. Create a token that's a copy of it. It gains haste until end of turn. Exile it at the beginning of the next end step.
// Storm (When you cast this spell, copy it for each spell cast before it this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MORDOR_ON_THE_MARCH, "Mordor on the March", "{3}{B}{R}")
        .spell(
            vec![],
            Effect::seq(vec![
                // Not a target: chosen as it resolves (rule 608.2d).
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Graveyard,
                    filter: ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Exile,
                    rest: RestDestination::Stay,
                    together: vec![],
                }
                .named("exiled"),
                token_copy(Objects::named("exiled"), Default::default()).named("created"),
                Effect::gain_keyword(Objects::named("created"), Keyword::Haste),
                // Rule 603.7c: the tokens created, fixed now.
                at_next_end_step(Effect::exile(Objects::named("created"))),
            ]),
        )
        .with_ability(Ability::storm())
}

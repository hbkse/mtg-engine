use crate::ids::INTELLECT_DEVOURER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Intellect Devourer: Devour Intellect — When this creature enters, each opponent exiles a card from their hand until this creature leaves the battlefield.
// Body Thief — You may play lands and cast spells from among cards exiled with this creature. If you cast a spell this way, you may spend mana as though it were mana of any color to cast it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(INTELLECT_DEVOURER, "Intellect Devourer", "{3}{B}", &["Horror"], 2, 4)
    .with_ability(
        Ability::when_enters(Effect::ForEachPlayer {
            players: PlayerRef::EachOpponent,
            effect: Box::new(Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::ThatPlayer,
                    from: CardSource::HandOf(PlayerRef::ThatPlayer),
                    filter: ObjectFilter::card_in_hand(),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Stay,
                    rest: RestDestination::Stay,
                    together: vec![],
                }
                .named("chosen"),
                // Rule 610.3: nothing is exiled if this creature has left.
                Effect::ExileUntilLeaves {
                    what: Objects::named("chosen"),
                    until: Objects::Matching(ObjectFilter::attached_self()),
                },
            ])),
        })
        .with_text("Devour Intellect — When this creature enters, each opponent exiles a card from their hand until this creature leaves the battlefield."),
    )
    .with_ability(Ability::Static(StaticAbility::may_play(exiled())))
    // Rule 609.4b.
    .with_ability(Ability::Static(
        StaticAbility::spend_mana_as_though(None, None).for_spells(exiled()),
    ))
}

/// "Cards exiled with this creature" (rule 607.2a).
fn exiled() -> ObjectFilter {
    ObjectFilter::card_in_exile().exiled_with_source()
}

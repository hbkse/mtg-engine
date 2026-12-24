use crate::ids::EYE_OF_DUSKMANTLE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{EventRole, ObjectFilter};

// Eye of Duskmantle: Flying, lifelink
// You may play lands and cast spells from among cards in your graveyard you've surveilled this turn. If you cast a spell this way, you pay life equal to its mana value rather than paying its mana cost.
pub fn card() -> CardDefinition {
    // Put there while surveilling (701.25a), not milled or left on top and
    // put there later.
    let surveilled = EventFilter::new(EventKind::ZoneChange)
        .by(Who::You)
        .with(EventPredicate::BySurveil);
    let mut may_play = StaticAbility::may_play(
        ObjectFilter::card_in_graveyard()
            .you_own()
            .events_this_turn(surveilled, EventRole::Object),
    );
    if let StaticAbility::MayPlay {
        life_for_mana_value,
        ..
    } = &mut may_play
    {
        *life_for_mana_value = true;
    }
    CardDefinition::creature(
        EYE_OF_DUSKMANTLE,
        "Eye of Duskmantle",
        "{5}{B}{B}",
        &["Eye"],
        3,
        8,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Lifelink])
    .with_ability(Ability::Static(may_play))
}

use crate::helpers::*;
use crate::ids::GRIM_REMINDER;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::CardDestination;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::event::EventKind;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Grim Reminder: Search your library for a nonland card and reveal it. Each opponent who cast a spell this turn with the same name as that card loses 6 life. Then shuffle.
// {B}{B}: Return this card from your graveyard to your hand. Activate only during your upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GRIM_REMINDER, "Grim Reminder", "{2}{B}")
.spell(vec![], Effect::seq(vec![
    Effect::Search { shuffle: false, filter: ObjectFilter::card_in_library().not_type(CardType::Land), max: Amount::Fixed(1), together: vec![], destination: CardDestination::Stay }.named("found"),
    Effect::Reveal(Objects::named("found")),
    Effect::when(
        Condition::happened_this_turn(EventFilter::new(EventKind::SpellCast).by(Who::Opponent).object(ObjectFilter::in_zone(FilterZone::Any).same_name_as(Objects::named("found")))),
        lose(6, PlayerRef::EachOpponent),
    ),
    Effect::Shuffle { player: PlayerRef::Controller },
]))
.with_ability(only_during_your_upkeep(from_graveyard(vec![mana("{B}{B}")], vec![], Effect::ReturnToHand(Objects::This), false)).with_text("{B}{B}: Return this card from your graveyard to your hand. Activate only during your upkeep."))
}

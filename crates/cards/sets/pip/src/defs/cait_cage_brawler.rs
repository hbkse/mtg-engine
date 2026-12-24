use crate::helpers::*;
use crate::ids::CAIT_CAGE_BRAWLER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Cait, Cage Brawler: During your turn, Cait has indestructible.
// Whenever Cait attacks, you and defending player each draw a card, then discard a card. Put two +1/+1 counters on Cait if you discarded the card with the greatest mana value among those cards or tied for greatest.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CAIT_CAGE_BRAWLER, "Cait, Cage Brawler", "{R}{G}", &["Human", "Warrior"], 1, 1).legendary().with_ability(Ability::as_long_as(Condition::YourTurn, StaticAbility::GrantAbility { filter: ObjectFilter::attached_self(), ability: Box::new(Ability::Keyword(Keyword::Indestructible)) })).with_ability(Ability::triggered(Trigger::this_attacks(), vec![], Effect::seq(vec![
 // Two players: you and defending player are each player.
 Effect::DrawCards { player: PlayerRef::EachPlayer, count: Amount::Fixed(1) },
 Effect::Discard { player: PlayerRef::EachPlayer, count: Some(Amount::Fixed(1)) }.named("discarded"),
 // Rule 202.3: the greatest mana value among the discarded cards.
 Effect::when(Condition::AmountAtLeast { amount: count(ObjectFilter::in_zone(FilterZone::Any).you_own().among(Objects::named("discarded")).mana_value_amount(Amount::Aggregate { over: Objects::named("discarded"), what: Aggregate::GreatestManaValue })), n: 1 }, plus_one(Objects::This, 2)),
 ])).with_text("Whenever Cait attacks, you and defending player each draw a card, then discard a card. Put two +1/+1 counters on Cait if you discarded the card with the greatest mana value among those cards or tied for greatest."))
}

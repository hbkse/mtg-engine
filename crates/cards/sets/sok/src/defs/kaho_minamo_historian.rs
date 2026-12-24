use crate::helpers::*;
use crate::ids::KAHO_MINAMO_HISTORIAN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::CardDestination;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Kaho, Minamo Historian: When Kaho enters, search your library for up to three instant cards, exile them, then shuffle.
// {X}, {T}: You may cast a spell with mana value X from among cards exiled with Kaho without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KAHO_MINAMO_HISTORIAN, "Kaho, Minamo Historian", "{2}{U}{U}", &["Human", "Wizard"], 2, 2)
.legendary()
.with_ability(Ability::when_enters(Effect::seq(vec![
    Effect::Search { shuffle: true, filter: ObjectFilter::card_in_library().with_type(CardType::Instant), max: Amount::Fixed(3), together: vec![], destination: CardDestination::ExileWithSource },
])).with_text("When Kaho enters, search your library for up to three instant cards, exile them, then shuffle."))
.with_ability(Ability::activated(vec![mana("{X}"), Cost::Tap], vec![], Effect::cast_any_number(
    Objects::Matching(ObjectFilter::card_in_exile().exiled_with_source()), true).cast_up_to(1).casting_spells(ObjectFilter::spell().mana_value_amount(Amount::X))).with_text("{X}, {T}: You may cast a spell with mana value X from among cards exiled with Kaho without paying its mana cost."))
}

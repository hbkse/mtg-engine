use crate::helpers::*;
use crate::ids::CHROMESCALE_DRAKE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Chromescale Drake: Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
// Flying
// When this creature enters, reveal the top three cards of your library. Put all artifact cards revealed this way into your hand and the rest into your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CHROMESCALE_DRAKE, "Chromescale Drake", "{6}{U}{U}{U}", &["Drake"], 3, 4)
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::Affinity(artifact()))
.with_ability(Ability::when_enters(Effect::seq(vec![
    Effect::reveal_top(Amount::Fixed(3)).named("revealed"),
    Effect::ReturnToHand(Objects::Matching(ObjectFilter::card_in_library().with_type(CardType::Artifact).among(Objects::named("revealed")))),
    Effect::PutIntoGraveyard(Objects::Matching(ObjectFilter::card_in_library().among(Objects::named("revealed")))),
])).with_text("When this creature enters, reveal the top three cards of your library. Put all artifact cards revealed this way into your hand and the rest into your graveyard."))
}

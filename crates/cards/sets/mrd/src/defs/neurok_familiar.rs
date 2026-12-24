use crate::ids::NEUROK_FAMILIAR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Neurok Familiar: Flying
// When this creature enters, reveal the top card of your library. If it's an artifact card, put it into your hand. Otherwise, put it into your graveyard.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::creature(NEUROK_FAMILIAR, "Neurok Familiar", "{1}{U}", &["Bird"], 1, 1)
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::when_enters(Effect::seq(vec![
    Effect::Reveal(top()).named("revealed"),
    Effect::if_else(Condition::Matches { what: Objects::named("revealed"), filter: ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Artifact) },
        Effect::ReturnToHand(Objects::named("revealed")), Effect::PutIntoGraveyard(Objects::named("revealed"))),
])).with_text("When this creature enters, reveal the top card of your library. If it's an artifact card, put it into your hand. Otherwise, put it into your graveyard."))
}

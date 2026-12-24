use crate::ids::EATER_OF_DAYS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;

// Eater of Days: Flying, trample
// When this creature enters, you skip your next two turns.
pub fn card() -> CardDefinition {
    CardDefinition::creature(EATER_OF_DAYS, "Eater of Days", "{4}", &["Leviathan"], 9, 8)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Flying, Keyword::Trample])
        .with_ability(
            Ability::when_enters(Effect::SkipTurns {
                player: PlayerRef::Controller,
                count: Amount::Fixed(2),
            })
            .with_text("When this creature enters, you skip your next two turns."),
        )
}

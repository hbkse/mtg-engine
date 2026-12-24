use crate::ids::LEVELER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Leveler: When this creature enters, exile all cards from your library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LEVELER, "Leveler", "{5}", &["Juggernaut"], 10, 10)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::when_enters(Effect::exile(Objects::Matching(
                ObjectFilter::card_in_library().you_own(),
            )))
            .with_text("When this creature enters, exile all cards from your library."),
        )
}

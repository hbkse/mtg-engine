use crate::ids::SILVERSTORM_SAMURAI;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Silverstorm Samurai: Flash
// Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SILVERSTORM_SAMURAI,
        "Silverstorm Samurai",
        "{4}{W}{W}",
        &["Fox", "Samurai"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::bushido(1))
}

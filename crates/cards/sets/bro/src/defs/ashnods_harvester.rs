use crate::ids::ASHNODS_HARVESTER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ashnod's Harvester: Whenever this creature attacks, exile target card from a graveyard.
// Unearth {1}{B} ({1}{B}: Return this card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ASHNODS_HARVESTER,
        "Ashnod's Harvester",
        "{2}",
        &["Construct"],
        3,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
            Effect::exile(Objects::Target(0)),
        )
        .with_text("Whenever this creature attacks, exile target card from a graveyard."),
    )
    .with_ability(Ability::unearth("{1}{B}"))
}

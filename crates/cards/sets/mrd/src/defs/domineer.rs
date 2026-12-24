use crate::ids::DOMINEER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::Predicate;

// Domineer: Enchant artifact creature
// You control enchanted artifact creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        DOMINEER,
        "Domineer",
        "{1}{U}{U}",
        ObjectFilter::creature().with(Predicate::Type(vec![CardType::Artifact])),
    )
    .with_ability(Ability::Static(StaticAbility::GainControlOfAttached))
}

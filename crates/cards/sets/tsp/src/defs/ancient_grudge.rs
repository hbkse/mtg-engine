use crate::ids::ANCIENT_GRUDGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ancient Grudge: Destroy target artifact.
// Flashback {G} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(ANCIENT_GRUDGE, "Ancient Grudge", "{1}{R}")
        .with_ability(Ability::flashback("{G}"))
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
}

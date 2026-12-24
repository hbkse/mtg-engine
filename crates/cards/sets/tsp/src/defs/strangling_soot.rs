use crate::ids::STRANGLING_SOOT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Strangling Soot: Destroy target creature with toughness 3 or less.
// Flashback {5}{R} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(STRANGLING_SOOT, "Strangling Soot", "{2}{B}")
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature().max_toughness(3),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_ability(Ability::flashback("{5}{R}"))
}

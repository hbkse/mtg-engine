use crate::helpers::*;
use crate::ids::SEVER_THE_BLOODLINE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sever the Bloodline: Exile target creature and all other creatures with the same name as that creature.
// Flashback {5}{B}{B} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SEVER_THE_BLOODLINE, "Sever the Bloodline", "{3}{B}")
        .with_ability(Ability::flashback("{5}{B}{B}"))
        .spell(
            vec![TargetSpec::creature()],
            Effect::exile(target_and_namesakes(ObjectFilter::creature())),
        )
}

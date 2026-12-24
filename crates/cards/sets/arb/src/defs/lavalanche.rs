use crate::ids::LAVALANCHE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Lavalanche: Lavalanche deals X damage to target player or planeswalker and each creature that player or that planeswalker's controller controls.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LAVALANCHE, "Lavalanche", "{X}{B}{R}{G}").spell(
        vec![TargetSpec::player_or_planeswalker()],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Several(vec![
                DamageTo::Target(0),
                DamageTo::Each(ObjectFilter::creature().controlled_by_target_or_its_controller(0)),
            ]),
            amount: Amount::X,
        },
    )
}

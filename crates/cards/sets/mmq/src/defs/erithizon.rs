use crate::helpers::*;
use crate::ids::ERITHIZON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Erithizon: Whenever this creature attacks, put a +1/+1 counter on target creature of defending player's choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ERITHIZON, "Erithizon", "{2}{G}{G}", &["Beast"], 4, 4).with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::creature()],
            plus_one_counter(Objects::Target(0)),
        )
        .targets_chosen_by(PlayerRef::DefendingPlayer)
        .with_text("Whenever this creature attacks, put a +1/+1 counter on target creature of defending player's choice."),
    )
}

use crate::helpers::*;
use crate::ids::HEDRON_CRAB;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Hedron Crab: Landfall — Whenever a land you control enters, target player mills three cards. (They put the top three cards of their library into their graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(HEDRON_CRAB, "Hedron Crab", "{U}", &["Crab"], 0, 2).with_ability(
        Ability::triggered(
            landfall(),
            vec![TargetSpec::player()],
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(3),
            },
        )
        .with_text("Landfall — Whenever a land you control enters, target player mills three cards. (They put the top three cards of their library into their graveyard.)"),
    )
}

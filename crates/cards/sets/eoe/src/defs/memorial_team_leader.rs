use crate::ids::MEMORIAL_TEAM_LEADER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::target::ObjectFilter;

// Memorial Team Leader: During your turn, other creatures you control get +1/+0.
// Warp {1}{R} (You may cast this card from your hand for its warp cost. Exile this creature at the beginning of the next end step, then you may cast it from exile on a later turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MEMORIAL_TEAM_LEADER,
        "Memorial Team Leader",
        "{3}{R}",
        &["Kavu", "Soldier"],
        4,
        3,
    )
    .with_ability(Ability::as_long_as(
        Condition::YourTurn,
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::creature().you_control().other(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(0),
        },
    ))
    .with_ability(Ability::warp("{1}{R}"))
}

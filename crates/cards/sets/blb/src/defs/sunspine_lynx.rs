use crate::helpers::*;
use crate::ids::SUNSPINE_LYNX;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType::Land, Supertype};
use mtg_engine_core::effect::{DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Sunspine Lynx: Players can't gain life.
// Damage can't be prevented.
// When this creature enters, it deals damage to each player equal to the number of nonbasic lands that player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUNSPINE_LYNX,
        "Sunspine Lynx",
        "{2}{R}{R}",
        &["Elemental", "Cat"],
        5,
        4,
    )
    .with_ability(Ability::Static(StaticAbility::cant_gain_life(Who::Any)))
    .with_ability(Ability::Static(StaticAbility::damage_cant_be_prevented()))
    .with_ability(
        Ability::triggered(Trigger::this_enters(), vec![], {
            let nonbasic = || {
                ObjectFilter::permanent()
                    .with_type(Land)
                    .not_supertype(Supertype::Basic)
            };
            // Rule 120.4: one damage event, dealt to both at the same time.
            Effect::damage_at_once(
                Objects::This,
                vec![
                    (
                        DamageTo::Players(PlayerRef::Controller),
                        count(nonbasic().you_control()),
                    ),
                    (
                        DamageTo::Players(PlayerRef::EachOpponent),
                        count(nonbasic().opponent_controls()),
                    ),
                ],
            )
        })
        .with_text("When this creature enters, it deals damage to each player equal to the number of nonbasic lands that player controls."),
    )
}

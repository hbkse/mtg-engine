use crate::ids::MYRKULS_EDICT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Myrkul's Edict: Roll a d20.
// 1—9 | Choose an opponent. That player sacrifices a creature of their choice.
// 10—19 | Each opponent sacrifices a creature of their choice.
// 20 | Each opponent sacrifices a creature with the greatest power among creatures that player controls.
pub fn card() -> CardDefinition {
    let sacrifice = |filter: ObjectFilter| Effect::PlayerSacrifices {
        player: PlayerRef::EachOpponent,
        filter,
        count: Amount::Fixed(1),
    };
    // Rules 706.1 / 706.3a.
    CardDefinition::sorcery(MYRKULS_EDICT, "Myrkul's Edict", "{1}{B}").spell(
        vec![],
        Effect::roll_die(
            20,
            vec![
                // Two-player exactness: the chosen opponent is the only one.
                (1, 9, sacrifice(ObjectFilter::creature())),
                (10, 19, sacrifice(ObjectFilter::creature())),
                (
                    20,
                    20,
                    sacrifice(ObjectFilter::creature().greatest_power_among_its_controllers()),
                ),
            ],
        ),
    )
}

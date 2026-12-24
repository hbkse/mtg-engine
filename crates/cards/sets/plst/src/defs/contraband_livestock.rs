use crate::helpers::*;
use crate::ids::CONTRABAND_LIVESTOCK;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Contraband Livestock: Exile target creature, then roll a d20.
// 1—9 | Its controller creates a 4/4 green Ox creature token.
// 10—19 | Its controller creates a 2/2 green Boar creature token.
// 20 | Its controller creates a 0/1 white Goat creature token.
pub fn card() -> CardDefinition {
    let its_controller_creates = |id| {
        Effect::create_tokens_for(
            PlayerRef::ControllerOfTarget(0),
            token("clb", id),
            Amount::Fixed(1),
        )
    };
    CardDefinition::instant(CONTRABAND_LIVESTOCK, "Contraband Livestock", "{1}{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)),
            // Rules 706.1 / 706.3a.
            Effect::roll_die(
                20,
                vec![
                    (1, 9, its_controller_creates(token_ids::OX_4_4_GREEN)),
                    (10, 19, its_controller_creates(token_ids::BOAR_2_2_GREEN)),
                    (20, 20, its_controller_creates(token_ids::GOAT)),
                ],
            ),
        ]),
    )
}

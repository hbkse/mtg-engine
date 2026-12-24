use crate::helpers::*;
use crate::ids::BOND_OF_REVIVAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Bond of Revival: Return target creature card from your graveyard to the battlefield. It gains haste until your next turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BOND_OF_REVIVAL, "Bond of Revival", "{4}{B}").spell(
        vec![TargetSpec::object(creature_card_in_your_graveyard())],
        Effect::seq(vec![
            Effect::put_onto_battlefield(Objects::Target(0)).named("entered"),
            Effect::UntilYourNextTurn(Box::new(Effect::gain_keyword(
                Objects::named("entered"),
                Keyword::Haste,
            ))),
        ]),
    )
}

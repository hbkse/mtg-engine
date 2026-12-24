use crate::helpers::*;
use crate::ids::MODEL_OF_UNITY;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Model of Unity: Whenever players finish voting, you and each opponent who voted for a choice you voted for may scry 2.
// {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MODEL_OF_UNITY, "Model of Unity", "{3}")
.with_ability(Ability::triggered(Trigger::players_finish_voting(), vec![], Effect::ForEachPlayer {
    // Rule 101.4: in turn order, whichever of them is "you".
    players: PlayerRef::EachPlayer,
    effect: Box::new(Effect::when(
        Condition::Any(vec![
            Condition::SamePlayer(PlayerRef::ThatPlayer, PlayerRef::Controller),
            Condition::SamePlayer(PlayerRef::ThatPlayer, PlayerRef::OpponentsVoting { for_yours: true }),
        ]),
        Effect::Optional { effect: Box::new(Effect::scry(2)) },
    )),
}).with_text("Whenever players finish voting, you and each opponent who voted for a choice you voted for may scry 2."))
.with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
}

use crate::ids::OWN_THE_DAY;
use mtg_engine_core::ability::{Ability, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Own the Day: Battlefront — This spell costs {1} less to cast for each opponent you attacked this turn.
// Untap all creatures that attacked this turn. After this main phase, there is an additional combat phase followed by an additional main phase.
pub fn card() -> CardDefinition {
    // Rule 508.1b: the player, not a planeswalker or battle.
    let opponents_you_attacked = Amount::CountPlayers {
        players: PlayerRef::EachOpponent,
        condition: Box::new(Condition::happened_this_turn(
            EventFilter::attacked(Who::You)
                .with(EventPredicate::ObjectAttackedPlayer(PlayerRef::ThatPlayer)),
        )),
    };
    CardDefinition::sorcery(OWN_THE_DAY, "Own the Day", "{4}{R}{R}")
        .with_ability(Ability::CostsLessBy(opponents_you_attacked))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::Untap(Objects::Matching(
                    ObjectFilter::creature().attacked_this_turn(),
                )),
                // Rule 500.8.
                Effect::additional_combat_and_main_phase(),
            ]),
        )
}

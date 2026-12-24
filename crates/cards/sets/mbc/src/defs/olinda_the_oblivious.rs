use crate::helpers::*;
use crate::ids::OLINDA_THE_OBLIVIOUS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ForAsLongAs, Objects, PlayerRef};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Olinda the Oblivious: Whenever Olinda enters or attacks, for each opponent, put an odor counter on up to one target creature that player controls without an odor counter on it. Each of those creatures has "At the beginning of your upkeep, you lose 2 life" for as long as it has an odor counter on it. (They continue to smell after Olinda has left the battlefield.)
pub fn card() -> CardDefinition {
    let odorous = || ObjectFilter::permanent().with_counter(named("odor"));
    CardDefinition::creature(
        OLINDA_THE_OBLIVIOUS,
        "Olinda the Oblivious",
        "{3}{B}",
        &["Skunk", "Rogue"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        // Two players: the one opponent's creature.
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![TargetSpec::object(opponents_creature().except(odorous())).optional()],
            Effect::seq(vec![
                put_counters(Objects::Target(0), named("odor"), 1),
                // Rule 611.2b: whatever becomes of Olinda.
                Effect::ForAsLongAs {
                    condition: ForAsLongAs::Matches {
                        what: Objects::Target(0),
                        filter: odorous(),
                    },
                    effect: Box::new(Effect::until_end_of_turn(
                        Objects::Target(0),
                        ContinuousEffectKind::GainAbility(Box::new(
                            Ability::triggered(
                                Trigger::your_upkeep(),
                                vec![],
                                lose(2, PlayerRef::Controller),
                            )
                            .with_text("At the beginning of your upkeep, you lose 2 life."),
                        )),
                    )),
                },
            ]),
        )
        .with_text("Whenever Olinda enters or attacks, for each opponent, put an odor counter on up to one target creature that player controls without an odor counter on it. Each of those creatures has \"At the beginning of your upkeep, you lose 2 life\" for as long as it has an odor counter on it."),
    )
}

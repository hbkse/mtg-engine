use crate::ids::TRIAL_OF_AGONY;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Trial of Agony: Choose two target creatures controlled by the same opponent. That player chooses one of those creatures. Trial of Agony deals 5 damage to that creature, and the other can't block this turn.
pub fn card() -> CardDefinition {
    let those = || ObjectFilter::creature().among_targets();
    CardDefinition::sorcery(TRIAL_OF_AGONY, "Trial of Agony", "{R}").spell(
        vec![
            TargetSpec::creature().opponent_controls(),
            TargetSpec::creature()
                .opponent_controls()
                .same_controller_as(0),
        ],
        Effect::seq(vec![
            // "That player": the opponent who controls the legal ones (one
            // may have become illegal, 608.2b).
            Effect::ForEachPlayer {
                players: PlayerRef::EachOpponent,
                effect: Box::new(Effect::ChooseObjects {
                    chooser: PlayerRef::ThatPlayer,
                    filter: those().controlled_by_that_player(),
                    count: Amount::Fixed(1),
                    add_to_chosen: true,
                    per_type: false,
                    up_to: false,
                    together: vec![],
                }),
            }
            .named("chosen"),
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(those().among(Objects::named("chosen"))),
                amount: Amount::Fixed(5),
            },
            Effect::restrict(
                Objects::Matching(those().other_than(Objects::named("chosen"))),
                Restriction::CantBlock,
            ),
        ]),
    )
}

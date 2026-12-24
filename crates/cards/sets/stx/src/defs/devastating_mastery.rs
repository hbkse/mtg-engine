use crate::helpers::*;
use crate::ids::DEVASTATING_MASTERY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::action::AlternativeCost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};

// Devastating Mastery: You may pay {2}{W}{W} rather than pay this spell's mana cost.
// If the {2}{W}{W} cost was paid, an opponent chooses up to two nonland permanents they control and returns them to their owner's hand.
// Destroy all nonland permanents.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        DEVASTATING_MASTERY,
        "Devastating Mastery",
        "{2}{W}{W}{W}{W}",
    )
    .with_ability(Ability::alternative_cost(cost("{2}{W}{W}")))
    .spell(
        vec![],
        Effect::seq(vec![
            Effect::when(
                Condition::AlternativeCostPaid(AlternativeCost::Printed),
                Effect::ForEachPlayer {
                    players: PlayerRef::EachOpponent,
                    effect: Box::new(Effect::seq(vec![
                        Effect::ChooseObjects {
                            add_to_chosen: false,
                            chooser: PlayerRef::ThatPlayer,
                            filter: nonland_permanent().controlled_by_that_player(),
                            count: Amount::Fixed(2),
                            per_type: false,
                            up_to: true,
                            together: vec![],
                        }
                        .named("chosen"),
                        Effect::ReturnToHand(Objects::named("chosen")),
                    ])),
                },
            ),
            Effect::Destroy(Objects::Matching(nonland_permanent())),
        ]),
    )
}

use crate::helpers::*;
use crate::ids::FALL_OF_THE_FIRST_CIVILIZATION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fall of the First Civilization: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — You and target opponent each draw two cards.
// II — Exile target artifact an opponent controls.
// III — Each player chooses three nonland permanents they control. Destroy all other nonland permanents.
pub fn card() -> CardDefinition {
    CardDefinition::saga(
        FALL_OF_THE_FIRST_CIVILIZATION,
        "Fall of the First Civilization",
        "{2}{W}",
    )
    .with_ability(
        Ability::chapter(
            &[1],
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::draw(2),
                Effect::DrawCards {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(2),
                },
            ]),
        )
        .with_text("I — You and target opponent each draw two cards."),
    )
    .with_ability(
        Ability::chapter(
            &[2],
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .opponent_controls(),
            )],
            Effect::exile(Objects::Target(0)),
        )
        .with_text("II — Exile target artifact an opponent controls."),
    )
    .with_ability(
        Ability::chapter(
            &[3],
            vec![],
            Effect::seq(vec![
                Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(Effect::ChooseObjects {
                        chooser: PlayerRef::ThatPlayer,
                        filter: nonland_permanent().controlled_by_that_player(),
                        count: Amount::Fixed(3),
                        add_to_chosen: true,
                        per_type: false,
                        up_to: false,
                        together: vec![],
                    }),
                }
                .named("chosen"),
                Effect::Destroy(Objects::Matching(
                    nonland_permanent().other_than(Objects::named("chosen")),
                )),
            ]),
        )
        .with_text("III — Each player chooses three nonland permanents they control. Destroy all other nonland permanents."),
    )
}

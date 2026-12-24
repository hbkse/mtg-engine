use crate::ids::RAGS_RICHES;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
// Rags // Riches
// Rags ({2}{B}{B}, Sorcery): All creatures get -2/-2 until end of turn.
// Riches ({5}{U}{U}, Sorcery): Aftermath (Cast this spell only from your graveyard. Then exile it.) Each opponent chooses a creature they control. You gain control of those creatures.
pub fn card() -> CardDefinition {
    let id = RAGS_RICHES;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::sorcery(id.clone(), "Rags", "{2}{B}{B}").spell(
            vec![],
            Effect::Pump {
                what: Objects::Matching(ObjectFilter::creature()),
                power: Amount::Fixed(-2),
                toughness: Amount::Fixed(-2),
            },
        ),
        CardDefinition::sorcery(id, "Riches", "{5}{U}{U}")
            .with_ability(Ability::aftermath())
            .spell(
                vec![],
                // Rule 101.4: each opponent chooses in turn, then you gain
                // control of the chosen creatures at once.
                Effect::seq(vec![
                    Effect::ForEachPlayer {
                        players: PlayerRef::EachOpponent,
                        effect: Box::new(Effect::ChooseObjects {
                            chooser: PlayerRef::ThatPlayer,
                            filter: ObjectFilter::creature().controlled_by_that_player(),
                            count: Amount::Fixed(1),
                            add_to_chosen: true,
                            per_type: false,
                            up_to: false,
                            together: vec![],
                        }),
                    }
                    .named("chosen"),
                    Effect::GainControl {
                        what: Objects::named("chosen"),
                        player: PlayerRef::Controller,
                        until_end_of_turn: false,
                    },
                ]),
            ),
    )
}

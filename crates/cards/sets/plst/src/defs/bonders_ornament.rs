use crate::helpers::*;
use crate::ids::BONDERS_ORNAMENT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Bonder's Ornament: {T}: Add one mana of any color.
// {4}, {T}: Each player who controls a permanent named Bonder's Ornament draws a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BONDERS_ORNAMENT, "Bonder's Ornament", "{3}")
        .with_ability(Ability::tap_for_mana_of_choice(&ANY_COLOR))
        .with_ability(
            Ability::activated(
                vec![mana("{4}"), Cost::Tap],
                vec![],
                Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(Effect::when(
                        Condition::AmountAtLeast {
                            amount: count(
                                ObjectFilter::permanent()
                                    .named("Bonder's Ornament")
                                    .controlled_by(ControllerFilter::ThatPlayer),
                            ),
                            n: 1,
                        },
                        Effect::DrawCards {
                            player: PlayerRef::ThatPlayer,
                            count: Amount::Fixed(1),
                        },
                    )),
                },
            )
            .with_text("{4}, {T}: Each player who controls a permanent named Bonder's Ornament draws a card."),
        )
}

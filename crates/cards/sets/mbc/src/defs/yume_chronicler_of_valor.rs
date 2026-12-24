use crate::helpers::*;
use crate::ids::YUME_CHRONICLER_OF_VALOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Yume, Chronicler of Valor: The first spell you cast during each of your turns has assist. When you cast that spell, if another player spent mana to cast it, you and that player each draw a card. (As you cast a spell with assist, you may choose another player. They may pay some or all of the generic mana in the spell's cost.)
pub fn card() -> CardDefinition {
    let first = || ObjectFilter::spell().nth_among_spells_this_turn(1, ObjectFilter::spell());
    CardDefinition::creature(YUME_CHRONICLER_OF_VALOR, "Yume, Chronicler of Valor", "{1}{W}", &["Human", "Druid"], 1, 2)
        .legendary()
        .with_ability(Ability::as_long_as(
            Condition::YourTurn,
            StaticAbility::SpellsYouCastHave {
                spells: first(),
                ability: Box::new(Ability::assist()),
            },
        ))
        .with_ability(
            // Who spent mana to cast a spell never changes, so the
            // intervening "if" (rule 603.4) is part of the event.
            Ability::triggered(
                Trigger::While {
                    trigger: Box::new(Trigger::casts(Who::You, first().another_player_spent_mana())),
                    condition: Condition::YourTurn,
                },
                vec![],
                Effect::seq(vec![
                    Effect::draw(1),
                    // "That player" is the one player other than you.
                    Effect::DrawCards {
                        player: PlayerRef::EachOpponent,
                        count: Amount::Fixed(1),
                    },
                ]),
            )
            .with_text("When you cast that spell, if another player spent mana to cast it, you and that player each draw a card."),
        )
}

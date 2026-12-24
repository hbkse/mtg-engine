use crate::helpers::*;
use crate::ids::MIRRODIN_BESIEGED;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Mirrodin Besieged: As this enchantment enters, choose Mirran or Phyrexian.
// • Mirran — Whenever you cast an artifact spell, create a 1/1 colorless Myr artifact creature token.
// • Phyrexian — At the beginning of your end step, draw a card, then discard a card. Then if there are fifteen or more artifact cards in your graveyard, target opponent loses the game.
pub fn card() -> CardDefinition {
    // Rule 614.12c: the ability of the anchor word chosen.
    let if_chosen = |word: usize, ability: Ability| {
        Ability::as_long_as(
            Condition::AnchorWordChosen(word),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(ability),
            },
        )
    };
    CardDefinition::enchantment(MIRRODIN_BESIEGED, "Mirrodin Besieged", "{2}{U}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::AnchorWord))
        .with_ability(if_chosen(
            0,
            Ability::triggered(
                Trigger::you_cast(ObjectFilter::spell().with_type(CardType::Artifact)),
                vec![],
                Effect::create_tokens(token("mh1", token_ids::MYR_1_1_COLORLESS), 1),
            )
            .with_text("Whenever you cast an artifact spell, create a 1/1 colorless Myr artifact creature token."),
        ))
        .with_ability(if_chosen(
            1,
            Ability::triggered(
                Trigger::your_end_step(),
                vec![TargetSpec::opponent()],
                Effect::seq(vec![
                    Effect::draw(1),
                    discard(1),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: count(
                                ObjectFilter::card_in_graveyard()
                                    .you_own()
                                    .with_type(CardType::Artifact),
                            ),
                            n: 15,
                        },
                        Effect::LoseGame {
                            player: PlayerRef::Target(0),
                        },
                    ),
                ]),
            )
            .with_text("At the beginning of your end step, draw a card, then discard a card. Then if there are fifteen or more artifact cards in your graveyard, target opponent loses the game."),
        ))
}

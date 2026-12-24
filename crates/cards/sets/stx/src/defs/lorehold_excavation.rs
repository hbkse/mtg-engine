use crate::helpers::*;
use crate::ids::LOREHOLD_EXCAVATION;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Lorehold Excavation: At the beginning of your end step, mill a card. If a land card was milled this way, you gain 1 life. Otherwise, this enchantment deals 1 damage to each opponent.
// {5}, Exile a creature card from your graveyard: Create a tapped 3/2 red and white Spirit creature token.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LOREHOLD_EXCAVATION, "Lorehold Excavation", "{R}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::End, Who::You),
                vec![],
                Effect::seq(vec![
                    Effect::Mill {
                        player: PlayerRef::Controller,
                        count: Amount::Fixed(1),
                    }.named("milled"),
                    Effect::if_else(
                        // Rule 701.17d: any of them, if several were milled.
                        one_exists(
                            ObjectFilter::in_zone(FilterZone::Any)
                                .among(Objects::named("milled"))
                                .with_type(CardType::Land),
                        ),
                        Effect::gain_life(1),
                        damage_each_opponent(1),
                    ),
                ]),
            )
            .with_text("At the beginning of your end step, mill a card. If a land card was milled this way, you gain 1 life. Otherwise, this enchantment deals 1 damage to each opponent."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    mana("{5}"),
                    Cost::ExileMatching(creature_card_in_your_graveyard()),
                ],
                vec![],
                Effect::create_tokens(token("stx", token_ids::SPIRIT_3_2_WHITE_RED), 1)
                    .tokens_tapped(),
            )
            .with_text("{5}, Exile a creature card from your graveyard: Create a tapped 3/2 red and white Spirit creature token."),
        )
}

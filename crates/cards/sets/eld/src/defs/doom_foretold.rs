use crate::helpers::*;
use crate::ids::DOOM_FORETOLD;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Doom Foretold: At the beginning of each player's upkeep, that player sacrifices a nonland, nontoken permanent of their choice. If that player can't, they discard a card, they lose 2 life, you draw a card, you gain 2 life, you create a 2/2 white Knight creature token with vigilance, then you sacrifice this enchantment.
pub fn card() -> CardDefinition {
    let sacrificable = || {
        ObjectFilter::permanent()
            .not_type(CardType::Land)
            .token(false)
            .triggering_player_controls()
    };
    CardDefinition::enchantment(DOOM_FORETOLD, "Doom Foretold", "{2}{W}{B}").with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::Any),
            vec![],
            Effect::if_else(
                Condition::AmountAtLeast {
                    amount: count(sacrificable()),
                    n: 1,
                },
                Effect::PlayerSacrifices {
                    player: PlayerRef::Triggering,
                    filter: ObjectFilter::permanent()
                        .not_type(CardType::Land)
                        .token(false),
                    count: Amount::Fixed(1),
                },
                Effect::seq(vec![
                    discard_for(1, PlayerRef::Triggering),
                    lose(2, PlayerRef::Triggering),
                    Effect::draw(1),
                    Effect::gain_life(2),
                    Effect::create_tokens(token("eld", token_ids::KNIGHT_2_2_WHITE_VIGILANCE), 1),
                    Effect::sacrifice(Objects::This),
                ]),
            ),
        )
        .with_text("At the beginning of each player's upkeep, that player sacrifices a nonland, nontoken permanent of their choice. If that player can't, they discard a card, they lose 2 life, you draw a card, you gain 2 life, you create a 2/2 white Knight creature token with vigilance, then you sacrifice this enchantment."),
    )
}

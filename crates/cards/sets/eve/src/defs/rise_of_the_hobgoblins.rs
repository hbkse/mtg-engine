use crate::helpers::*;
use crate::ids::RISE_OF_THE_HOBGOBLINS;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;

// Rise of the Hobgoblins: When this enchantment enters, you may pay {X}. If you do, create X 1/1 red and white Goblin Soldier creature tokens.
// {R/W}: Red creatures and white creatures you control gain first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(RISE_OF_THE_HOBGOBLINS, "Rise of the Hobgoblins", "{R/W}{R/W}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{X}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::create_tokens_for(
                        PlayerRef::Controller,
                        token("eve", token_ids::GOBLIN_SOLDIER),
                        Amount::X,
                    ))),
                    otherwise: None,
                },
            )
            .with_text("When this enchantment enters, you may pay {X}. If you do, create X 1/1 red and white Goblin Soldier creature tokens."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{R/W}")],
                vec![],
                Effect::gain_keyword(
                    Objects::Matching(creatures_you_control().color(Color::Red).color(Color::White)),
                    Keyword::FirstStrike,
                ),
            )
            .with_text("{R/W}: Red creatures and white creatures you control gain first strike until end of turn."),
        )
}

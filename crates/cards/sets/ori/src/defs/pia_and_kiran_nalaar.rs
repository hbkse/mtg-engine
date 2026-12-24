use crate::helpers::*;
use crate::ids::PIA_AND_KIRAN_NALAAR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Pia and Kiran Nalaar: When Pia and Kiran Nalaar enters, create two 1/1 colorless Thopter artifact creature tokens with flying.
// {2}{R}, Sacrifice an artifact: Pia and Kiran Nalaar deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PIA_AND_KIRAN_NALAAR,
        "Pia and Kiran Nalaar",
        "{2}{R}{R}",
        &["Human", "Artificer"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("ori", token_ids::THOPTER_1_1_COLORLESS), 2))
            .with_text("When Pia and Kiran Nalaar enters, create two 1/1 colorless Thopter artifact creature tokens with flying."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}{R}"),
                Cost::SacrificeMatching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .you_control(),
                ),
            ],
            vec![TargetSpec::any_target()],
            Effect::damage(2, 0),
        )
        .with_text("{2}{R}, Sacrifice an artifact: Pia and Kiran Nalaar deals 2 damage to any target."),
    )
}

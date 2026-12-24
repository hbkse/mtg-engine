use crate::helpers::*;
use crate::ids::MARWYN_THE_PRESERVER;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Marwyn, the Preserver: Lands you control have hexproof. (They can't be the targets of spells or abilities your opponents control.)
// {2}: Return target land card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARWYN_THE_PRESERVER,
        "Marwyn, the Preserver",
        "{1}{G}",
        &["Elf", "Druid"],
        3,
        2,
    )
    .legendary()
    .with_ability(Ability::grant(
        ObjectFilter::permanent()
            .with_type(CardType::Land)
            .you_control(),
        Hexproof,
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{2}")],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Land)
                    .you_control(),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("{2}: Return target land card from your graveyard to your hand."),
    )
}

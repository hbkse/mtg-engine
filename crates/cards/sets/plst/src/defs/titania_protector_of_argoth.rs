use crate::helpers::*;
use crate::ids::TITANIA_PROTECTOR_OF_ARGOTH;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Titania, Protector of Argoth: When Titania enters, return target land card from your graveyard to the battlefield.
// Whenever a land you control is put into a graveyard from the battlefield, create a 5/3 green Elemental creature token.
pub fn card() -> CardDefinition {
    let land = || ObjectFilter::permanent().with_type(CardType::Land);
    CardDefinition::creature(TITANIA_PROTECTOR_OF_ARGOTH, "Titania, Protector of Argoth", "{3}{G}{G}", &["Elemental"], 5, 3)
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .with_type(CardType::Land),
            )],
            Effect::put_onto_battlefield(Objects::Target(0)),
        )
        .with_text("When Titania enters, return target land card from your graveyard to the battlefield."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::put_into_graveyard_from(land().you_control(), FilterZone::Battlefield),
            vec![],
            Effect::create_tokens(token("c14", token_ids::ELEMENTAL_5_3_GREEN), 1),
        )
        .with_text("Whenever a land you control is put into a graveyard from the battlefield, create a 5/3 green Elemental creature token."),
    )
}

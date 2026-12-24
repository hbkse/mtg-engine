use crate::helpers::*;
use crate::ids::TALE_OF_TINUVIEL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Tale of Tinúviel: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Target creature you control gains indestructible for as long as you control this Saga.
// II — Return target creature card from your graveyard to the battlefield.
// III — Up to two target creatures you control each gain lifelink until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::saga(TALE_OF_TINUVIEL, "Tale of Tinúviel", "{3}{W}{W}")
    .with_ability(
        Ability::chapter(
            &[1],
            vec![TargetSpec::object(creatures_you_control())],
            // Rule 611.2b: it ends as you stop controlling the Saga.
            Effect::ForAsLongAs {
                condition: ForAsLongAs::YouControlSource,
                effect: Box::new(Effect::gain_keyword(
                    Objects::Target(0),
                    Keyword::Indestructible,
                )),
            },
        )
        .with_text("I — Target creature you control gains indestructible for as long as you control this Saga."),
    )
    .with_ability(
        Ability::chapter(
            &[2],
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::put_onto_battlefield(Objects::Target(0)),
        )
        .with_text("II — Return target creature card from your graveyard to the battlefield."),
    )
    .with_ability(
        Ability::chapter(
            &[3],
            vec![TargetSpec::object(creatures_you_control()).up_to(Amount::Fixed(2))],
            Effect::gain_keyword(Objects::EachTarget, Keyword::Lifelink),
        )
        .with_text("III — Up to two target creatures you control each gain lifelink until end of turn."),
    )
}

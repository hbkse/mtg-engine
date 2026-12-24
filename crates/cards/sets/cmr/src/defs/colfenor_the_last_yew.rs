use crate::helpers::*;
use crate::ids::COLFENOR_THE_LAST_YEW;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Colfenor, the Last Yew: Reach, vigilance
// Whenever Colfenor or another creature you control dies, return up to one other target creature card with lesser toughness from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(COLFENOR_THE_LAST_YEW, "Colfenor, the Last Yew", "{3}{W}{B}{G}", &["Treefolk", "Shaman"], 3, 7)
    .legendary()
    .with_keywords(&[Keyword::Reach, Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::attached_self(),
                creatures_you_control().other(),
            ])),
            vec![TargetSpec::object(
                creature_card_in_your_graveyard()
                    .other_than(Objects::Triggering)
                    // Rule 608.2h: the toughness of the creature that died,
                    // as it last existed on the battlefield.
                    .max_toughness_amount(Amount::Plus(
                        Box::new(Amount::Quantity {
                            of: Objects::Triggering,
                            what: Quantity::Toughness,
                        }),
                        -1,
                    )),
            )
            .optional()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("Whenever Colfenor or another creature you control dies, return up to one other target creature card with lesser toughness from your graveyard to your hand."),
    )
}

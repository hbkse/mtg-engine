use crate::helpers::*;
use crate::ids::NIKO_DEFIES_DESTINY;
use mtg_engine_core::ability::{Ability, KeywordAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects, PlayerRef};
use mtg_engine_core::mana::{ManaRestriction, ManaType::*, SpecialActionKind};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Niko Defies Destiny: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — You gain 2 life for each foretold card you own in exile.
// II — Add {W}{U}. Spend this mana only to foretell cards or cast spells that have foretell.
// III — Return target card with foretell from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::saga(NIKO_DEFIES_DESTINY, "Niko Defies Destiny", "{1}{W}{U}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Scaled(
                        Box::new(count(
                            ObjectFilter::card_in_exile()
                                .you_own()
                                .with(Predicate::Foretold),
                        )),
                        2,
                    ),
                },
            )
            .with_text("I — You gain 2 life for each foretold card you own in exile."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![],
                // Rules 106.6 / 702.143a.
                Effect::ProduceMana {
                    mana: ManaProduce::Fixed(vec![White, Blue]),
                    restriction: Some(ManaRestriction {
                        spells: Some(
                            ObjectFilter::spell()
                                .with_keyword_ability(KeywordAbility::Foretell, true),
                        ),
                        special_actions: vec![SpecialActionKind::Foretell],
                        ..Default::default()
                    }),
                    rider: None,
                    persistent: false,
                },
            )
            .with_text("II — Add {W}{U}. Spend this mana only to foretell cards or cast spells that have foretell."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .with_keyword_ability(KeywordAbility::Foretell, true),
                )],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("III — Return target card with foretell from your graveyard to your hand."),
        )
}

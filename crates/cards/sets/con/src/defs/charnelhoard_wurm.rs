use crate::ids::CHARNELHOARD_WURM;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Charnelhoard Wurm: Trample
// Whenever this creature deals damage to an opponent, you may return target card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHARNELHOARD_WURM,
        "Charnelhoard Wurm",
        "{4}{B}{R}{G}",
        &["Wurm"],
        6,
        6,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                None,
                DamageRecipient::Player(Who::Opponent),
            ),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().you_own(),
            )],
            Effect::Optional {
                effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
            },
        )
        .with_text("Whenever this creature deals damage to an opponent, you may return target card from your graveyard to your hand."),
    )
}

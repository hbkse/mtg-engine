use crate::ids::LEONIN_RELIC_WARDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Leonin Relic-Warder: When this creature enters, you may exile target artifact or enchantment.
// When this creature leaves the battlefield, return the exiled card to the battlefield under its owner's control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LEONIN_RELIC_WARDER,
        "Leonin Relic-Warder",
        "{W}{W}",
        &["Cat", "Cleric"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Enchantment]),
            )],
            Effect::Optional {
                effect: Box::new(Effect::ExileWithSource(Objects::Target(0))),
            },
        )
        .with_text("When this creature enters, you may exile target artifact or enchantment."),
    )
    .with_ability(
        // Rule 607.2a: the two abilities are linked; the card is exiled with
        // this permanent.
        Ability::triggered(
            Trigger::leaves_battlefield(ObjectFilter::attached_self()),
            vec![],
            Effect::PutOntoBattlefield {
                what: Objects::ExiledWithThis,
                owner_controls: true,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        )
        .with_text("When this creature leaves the battlefield, return the exiled card to the battlefield under its owner's control."),
    )
}

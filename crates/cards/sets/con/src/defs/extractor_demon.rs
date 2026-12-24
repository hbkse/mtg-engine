use crate::ids::EXTRACTOR_DEMON;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Extractor Demon: Flying
// Whenever another creature leaves the battlefield, you may have target player mill two cards.
// Unearth {2}{B} ({2}{B}: Return this card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EXTRACTOR_DEMON,
        "Extractor Demon",
        "{4}{B}{B}",
        &["Demon"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::leaves_battlefield(ObjectFilter::creature().other()),
            vec![TargetSpec::player()],
            Effect::Optional {
                effect: Box::new(Effect::Mill {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(2),
                }),
            },
        )
        .with_text("Whenever another creature leaves the battlefield, you may have target player mill two cards."),
    )
    .with_ability(Ability::unearth("{2}{B}"))
}

use crate::ids::ICEBERG_CANCRIX;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Iceberg Cancrix: Whenever another snow permanent you control enters, you may have target player mill two cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ICEBERG_CANCRIX, "Iceberg Cancrix", "{1}{U}", &["Crab"], 0, 4)
        .with_supertype(Supertype::Snow)
        .with_ability(
            Ability::triggered(
                Trigger::enters(
                    ObjectFilter::permanent().supertype(Supertype::Snow).you_control().other(),
                ),
                vec![TargetSpec::player()],
                Effect::Optional {
                    effect: Box::new(Effect::Mill {
                        player: PlayerRef::Target(0),
                        count: Amount::Fixed(2),
                    }),
                },
            )
            .with_text("Whenever another snow permanent you control enters, you may have target player mill two cards."),
        )
}

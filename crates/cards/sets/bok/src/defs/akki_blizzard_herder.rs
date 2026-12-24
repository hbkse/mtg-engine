use crate::ids::AKKI_BLIZZARD_HERDER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;

// Akki Blizzard-Herder: When this creature dies, each player sacrifices a land of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AKKI_BLIZZARD_HERDER,
        "Akki Blizzard-Herder",
        "{1}{R}",
        &["Goblin", "Shaman"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            Effect::PlayerSacrifices {
                player: PlayerRef::EachPlayer,
                filter: ObjectFilter::permanent().with_type(CardType::Land),
                count: Amount::Fixed(1),
            },
        )
        .with_text("When this creature dies, each player sacrifices a land of their choice."),
    )
}

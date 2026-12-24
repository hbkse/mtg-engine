use crate::ids::DRUID_OF_PURIFICATION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Druid of Purification: When this creature enters, starting with you, each player may choose an artifact or enchantment you don't control. Destroy each permanent chosen this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRUID_OF_PURIFICATION,
        "Druid of Purification",
        "{3}{G}",
        &["Human", "Druid"],
        2,
        3,
    )
    .with_ability(
        // Rule 608.2d: the choices are made in turn, then everything chosen
        // is destroyed at once.
        Ability::when_enters(Effect::seq(vec![
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayerStartingWithYou,
                effect: Box::new(
                    Effect::ChooseObjects {
                        chooser: PlayerRef::ThatPlayer,
                        filter: ObjectFilter::permanent()
                            .any_type(&[CardType::Artifact, CardType::Enchantment])
                            .opponent_controls(),
                        count: Amount::Fixed(1),
                        add_to_chosen: false,
                        per_type: false,
                        up_to: true,
                        together: vec![],
                    }
                    .joining("chosen"),
                ),
            },
            Effect::Destroy(Objects::named("chosen")),
        ]))
        .with_text("When this creature enters, starting with you, each player may choose an artifact or enchantment you don't control. Destroy each permanent chosen this way."),
    )
}

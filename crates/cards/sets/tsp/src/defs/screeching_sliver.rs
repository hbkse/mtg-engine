use crate::ids::SCREECHING_SLIVER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Screeching Sliver: All Slivers have "{T}: Target player mills a card."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCREECHING_SLIVER,
        "Screeching Sliver",
        "{U}",
        &["Sliver"],
        1,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::permanent().subtype("Sliver"),
        ability: Box::new(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::player()],
                Effect::Mill {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(1),
                },
            )
            .with_text("{T}: Target player mills a card."),
        ),
    }))
}

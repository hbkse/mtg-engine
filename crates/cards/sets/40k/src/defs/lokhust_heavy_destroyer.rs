use crate::ids::LOKHUST_HEAVY_DESTROYER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Lokhust Heavy Destroyer: Flying
// Enmitic Exterminator — When this creature enters, each player sacrifices a creature of their choice.
// Unearth {5}{B}{B}{B} ({5}{B}{B}{B}: Return this card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOKHUST_HEAVY_DESTROYER,
        "Lokhust Heavy Destroyer",
        "{1}{B}{B}{B}",
        &["Necron"],
        3,
        2,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::PlayerSacrifices {
                player: PlayerRef::EachPlayer,
                filter: ObjectFilter::creature(),
                count: Amount::Fixed(1),
            },
        )
        .with_text("Enmitic Exterminator — When this creature enters, each player sacrifices a creature of their choice."),
    )
    .with_ability(Ability::unearth("{5}{B}{B}{B}"))
}

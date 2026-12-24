use crate::ids::DORMANT_SLIVER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Dormant Sliver: All Sliver creatures have defender.
// All Slivers have "When this permanent enters, draw a card."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DORMANT_SLIVER,
        "Dormant Sliver",
        "{2}{G}{U}",
        &["Sliver"],
        2,
        2,
    )
    .with_ability(Ability::grant(
        ObjectFilter::creature().subtype("Sliver"),
        Keyword::Defender,
    ))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::permanent().subtype("Sliver"),
        ability: Box::new(
            Ability::when_enters(Effect::draw(1))
                .with_text("When this permanent enters, draw a card."),
        ),
    }))
}

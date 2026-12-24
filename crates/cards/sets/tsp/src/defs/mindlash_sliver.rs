use crate::helpers::*;
use crate::ids::MINDLASH_SLIVER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Mindlash Sliver: All Slivers have "{1}, Sacrifice this permanent: Each player discards a card."
pub fn card() -> CardDefinition {
    CardDefinition::creature(MINDLASH_SLIVER, "Mindlash Sliver", "{B}", &["Sliver"], 1, 1)
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            // Every player's Slivers.
            filter: ObjectFilter::permanent().subtype("Sliver"),
            ability: Box::new(
                Ability::activated(
                    vec![Cost::Mana(cost("{1}")), Cost::SacrificeThis],
                    vec![],
                    discard_for(1, PlayerRef::EachPlayer),
                )
                .with_text("{1}, Sacrifice this permanent: Each player discards a card."),
            ),
        }))
}

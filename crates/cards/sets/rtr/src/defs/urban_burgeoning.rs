use crate::ids::URBAN_BURGEONING;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Urban Burgeoning: Enchant land
// Enchanted land has "Untap this land during each other player's untap step."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        URBAN_BURGEONING,
        "Urban Burgeoning",
        "{G}",
        ObjectFilter::permanent().with_type(CardType::Land),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(Ability::Static(
            StaticAbility::UntapDuringOtherPlayersUntapSteps {
                filter: ObjectFilter::attached_self(),
            },
        )),
    }))
}

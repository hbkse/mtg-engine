use crate::ids::SHIMMER;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Shimmer: As this enchantment enters, choose a land type.
// Each land of the chosen type has phasing. (It phases in or out before its controller untaps during each of their untap steps. While it's phased out, it's treated as though it doesn't exist.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SHIMMER, "Shimmer", "{2}{U}{U}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::LandType))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::permanent()
                .with_type(CardType::Land)
                .chosen_type(),
            ability: Box::new(Ability::Keyword(Keyword::Phasing)),
        }))
}

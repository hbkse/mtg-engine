use crate::helpers::*;
use crate::ids::WE_RIDE_AT_DAWN;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// We Ride at Dawn: Legendary creature spells you cast have convoke. (Your creatures can help cast those spells. Each creature you tap while casting a legendary creature spell pays for {1} or one mana of that creature's color.)
// Whenever your commander attacks, create a 1/1 red Mercenary creature token with "{T}: Target creature you control gets +1/+0 until end of turn. Activate only as a sorcery."
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(WE_RIDE_AT_DAWN, "We Ride at Dawn", "{2}{W}")
        .with_ability(Ability::Static(StaticAbility::SpellsYouCastHave {
            spells: ObjectFilter::spell()
                .with_type(CardType::Creature)
                .supertype(Supertype::Legendary),
            ability: Box::new(Ability::Keyword(Keyword::Convoke)),
        }))
        .with_ability(
            Ability::triggered(
                // Rule 903.3: outside a Commander game there is none.
                Trigger::attacks(
                    ObjectFilter::permanent()
                        .commander()
                        .owned_by(ControllerFilter::You),
                ),
                vec![],
                create_mercenary(Amount::Fixed(1)),
            )
            .with_text("Whenever your commander attacks, create a 1/1 red Mercenary creature token with \"{T}: Target creature you control gets +1/+0 until end of turn. Activate only as a sorcery.\""),
        )
}

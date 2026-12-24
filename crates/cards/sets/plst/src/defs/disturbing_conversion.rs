use crate::helpers::*;
use crate::ids::DISTURBING_CONVERSION;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Disturbing Conversion: Flash
// Enchant creature
// When this Aura enters, each player mills two cards.
// Enchanted creature gets -X/-0, where X is the number of cards in its controller's graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        DISTURBING_CONVERSION,
        "Disturbing Conversion",
        "{1}{U}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::when_enters(Effect::Mill {
            player: PlayerRef::EachPlayer,
            count: Amount::Fixed(2),
        })
        .with_text("When this Aura enters, each player mills two cards."),
    )
    // Rules 613.4c / 303.4: "its controller" is the enchanted creature's,
    // counted continuously (ruling).
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: Amount::Scaled(
            Box::new(count(
                ObjectFilter::card_in_graveyard().controlled_by_controller_of_attached(),
            )),
            -1,
        ),
        toughness: Amount::Fixed(0),
    }))
}

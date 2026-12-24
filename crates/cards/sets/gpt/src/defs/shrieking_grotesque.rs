use crate::helpers::*;
use crate::ids::SHRIEKING_GROTESQUE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::TargetSpec;

// Shrieking Grotesque: Flying
// When this creature enters, if {B} was spent to cast it, target player discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHRIEKING_GROTESQUE,
        "Shrieking Grotesque",
        "{2}{W}",
        &["Gargoyle"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        // Rule 603.4: an intervening "if".
        Ability::triggered_if(
            Trigger::this_enters(),
            spent(ManaType::Black),
            vec![TargetSpec::player()],
            Effect::Discard {
                player: PlayerRef::Target(0),
                count: Some(Amount::Fixed(1)),
            },
        )
        .with_text("When this creature enters, if {B} was spent to cast it, target player discards a card."),
    )
}

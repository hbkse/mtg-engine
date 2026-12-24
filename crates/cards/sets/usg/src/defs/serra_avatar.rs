use crate::ids::SERRA_AVATAR;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Serra Avatar: Serra Avatar's power and toughness are each equal to your life total.
// When Serra Avatar is put into a graveyard from anywhere, shuffle it into its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SERRA_AVATAR, "Serra Avatar", "{4}{W}{W}{W}", &["Avatar"], 0, 0)
        .star_pt(true, true)
        // Rule 604.3: a characteristic-defining ability.
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: Amount::LifeOf(PlayerRef::Controller),
                toughness: Amount::LifeOf(PlayerRef::Controller),
            },
        ))
        .with_ability(
            // Rule 113.6k: it triggers on the card in the graveyard, from
            // whatever zone it came.
            Ability::triggered_from_graveyard(
                Trigger::put_into_graveyard_from(ObjectFilter::attached_self(), FilterZone::Any),
                None,
                vec![],
                Effect::PutIntoLibrary {
                    what: Objects::This,
                    position: LibraryPosition::Shuffled,
                },
            )
            .with_text("When Serra Avatar is put into a graveyard from anywhere, shuffle it into its owner's library."),
        )
}

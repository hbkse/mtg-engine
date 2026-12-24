use crate::helpers::*;
use crate::ids::STAY_HIDDEN_STAY_SILENT;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Stay Hidden, Stay Silent: Enchant creature
// When this Aura enters, tap enchanted creature.
// Enchanted creature doesn't untap during its controller's untap step.
// {4}{U}{U}: Shuffle enchanted creature into its owner's library, then manifest dread. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        STAY_HIDDEN_STAY_SILENT,
        "Stay Hidden, Stay Silent",
        "{1}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::when_enters(Effect::Tap(Objects::Attached))
            .with_text("When this Aura enters, tap enchanted creature."),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::DoesntUntap,
    }))
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{4}{U}{U}")],
            vec![],
            Effect::seq(vec![
                Effect::PutIntoLibrary {
                    what: Objects::Attached,
                    position: LibraryPosition::Shuffled,
                },
                Effect::manifest_dread(),
            ]),
        )
        .with_text("{4}{U}{U}: Shuffle enchanted creature into its owner's library, then manifest dread. Activate only as a sorcery."),
    )
}

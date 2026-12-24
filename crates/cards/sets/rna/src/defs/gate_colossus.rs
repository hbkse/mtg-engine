use crate::ids::GATE_COLOSSUS;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Gate Colossus: Affinity for Gates. This creature can't be blocked by creatures with power 2 or less. Whenever a Gate you control enters, you may put this card from your graveyard on top of your library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GATE_COLOSSUS, "Gate Colossus", "{8}", &["Construct"], 8, 8)
        .also_type(Artifact)
        .with_ability(Ability::Affinity(
            ObjectFilter::permanent().subtype("Gate").you_control(),
        ))
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().max_power(2)),
        }))
        .with_ability(Ability::triggered_from_graveyard(
            Trigger::enters(
                ObjectFilter::permanent()
                    .with_type(Land)
                    .subtype("Gate")
                    .you_control(),
            ),
            None,
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::PutIntoLibrary {
                    what: Objects::This,
                    position: LibraryPosition::Top,
                }),
            },
        ).with_text("Whenever a Gate you control enters, you may put this card from your graveyard on top of your library."))
}

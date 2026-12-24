use crate::ids::PROTECTOR_OF_THE_CROWN;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Protector of the Crown: When this creature enters, you become the monarch.
// All damage that would be dealt to you is dealt to this creature instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PROTECTOR_OF_THE_CROWN,
        "Protector of the Crown",
        "{5}{W}",
        &["Giant", "Soldier"],
        2,
        5,
    )
    .with_ability(
        Ability::when_enters(Effect::become_monarch(PlayerRef::Controller))
            .with_text("When this creature enters, you become the monarch."),
    )
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::damage_to_player(Who::You, None, None),
        instead: Instead::RedirectTo(ObjectFilter::attached_self()),
    }))
}

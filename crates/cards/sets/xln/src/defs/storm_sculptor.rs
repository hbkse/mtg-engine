use crate::helpers::*;
use crate::ids::STORM_SCULPTOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Storm Sculptor: This creature can't be blocked.
// When this creature enters, return a creature you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STORM_SCULPTOR,
        "Storm Sculptor",
        "{3}{U}",
        &["Merfolk", "Wizard"],
        3,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlocked,
    }))
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            // Not targeted: the creature is chosen as it resolves.
            Effect::choose_objects(PlayerRef::Controller, creatures_you_control(), 1)
                .named("chosen"),
            Effect::ReturnToHand(Objects::named("chosen")),
        ]))
        .with_text("When this creature enters, return a creature you control to its owner's hand."),
    )
}

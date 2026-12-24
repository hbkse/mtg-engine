use crate::helpers::*;
use crate::ids::LURKING_INFORMANT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Lurking Informant: ({U/B} can be paid with either {U} or {B}.)
// {2}, {T}: Look at the top card of target player's library. You may put that card into that player's graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LURKING_INFORMANT, "Lurking Informant", "{1}{U/B}", &["Human", "Rogue"], 1, 2)
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap],
                vec![TargetSpec::player()],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibraryOf {
                        of: PlayerRef::Target(0),
                        count: 1,
                    },
                    filter: ObjectFilter::in_zone(FilterZone::Library),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Graveyard,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            )
            .with_text("{2}, {T}: Look at the top card of target player's library. You may put that card into that player's graveyard."),
        )
}

use crate::helpers::*;
use crate::ids::TRICKERY_CHARM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Trickery Charm: Choose one —
// • Target creature gains flying until end of turn.
// • Target creature becomes the creature type of your choice until end of turn.
// • Look at the top four cards of your library, then put them back in any order.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TRICKERY_CHARM, "Trickery Charm", "{U}").modal(vec![
        (
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
        ),
        (
            vec![TargetSpec::creature()],
            become_type_of_choice(Objects::Target(0)),
        ),
        (vec![], rearrange_top(Amount::Fixed(4))),
    ])
}

use crate::helpers::*;
use crate::ids::COVERT_CUTPURSE_COVETOUS_GEIST;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{EventRole, TargetSpec};

// Covert Cutpurse: When this creature enters, destroy target creature you don't control that was dealt damage this turn.
// Disturb {4}{B} (You may cast this card from your graveyard transformed for its disturb cost.)
// // Covetous Geist: Flying, deathtouch
// If Covetous Geist would be put into a graveyard from anywhere, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COVERT_CUTPURSE_COVETOUS_GEIST,
        "Covert Cutpurse",
        "{2}{B}",
        &["Human", "Rogue"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                opponents_creature()
                    .events_this_turn(EventFilter::new(EventKind::DamageDealt), EventRole::Object),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When this creature enters, destroy target creature you don't control that was dealt damage this turn."),
    )
    .with_ability(Ability::disturb("{4}{B}"))
    .with_back_face(
        CardDefinition::creature(
            COVERT_CUTPURSE_COVETOUS_GEIST,
            "Covetous Geist",
            "",
            &["Spirit", "Rogue"],
            2,
            2,
        )
        .with_color_indicator(&[Color::Black])
        .with_keywords(&[Keyword::Flying, Keyword::Deathtouch])
        .with_ability(exile_instead_of_graveyard()),
    )
}

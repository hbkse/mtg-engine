use crate::ids::SAKASHIMAS_PROTEGE;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Sakashima's Protege: Flash
// Cascade (When you cast this spell, exile cards from the top of your library until you exile a nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards on the bottom in a random order.)
// You may have this creature enter as a copy of any permanent that entered this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAKASHIMAS_PROTEGE,
        "Sakashima's Protege",
        "{4}{U}{U}",
        &["Shapeshifter"],
        3,
        1,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::cascade())
    // Rules 707.2 / 614.1c.
    .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
        of: ObjectFilter::permanent().entered_zone_this_turn(),
        except: CopyExceptions::default(),
        then: None,
    }))
}

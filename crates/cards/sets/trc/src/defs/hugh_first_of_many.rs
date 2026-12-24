use crate::ids::HUGH_FIRST_OF_MANY;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Hugh, First of Many: Artifact spells you cast have replicate {2}{U}. (Whenever you cast an artifact spell, copy it for each time you paid its replicate cost. Each copy becomes a token.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HUGH_FIRST_OF_MANY,
        "Hugh, First of Many",
        "{1}{W}{U}{B}",
        &["Borg"],
        3,
        4,
    )
    .legendary()
    .also_type(CardType::Artifact)
    .with_ability(Ability::Static(StaticAbility::SpellsYouCastHave {
        spells: ObjectFilter::spell().with_type(CardType::Artifact),
        ability: Box::new(Ability::replicate("{2}{U}")),
    }))
}

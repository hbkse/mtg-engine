use crate::helpers::*;
use crate::ids::ELDA_CONJURER_OF_SPECTACLE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Elda, Conjurer of Spectacle: The first nonlegendary creature spell you cast each turn has demonstrate. (When you cast that spell, you may copy it. If you do, choose an opponent to also copy it. Each copy becomes a token.)
pub fn card() -> CardDefinition {
    let nonlegendary_creature = || {
        ObjectFilter::spell()
            .with_type(CardType::Creature)
            .not_supertype(Supertype::Legendary)
    };
    CardDefinition::creature(
        ELDA_CONJURER_OF_SPECTACLE,
        "Elda, Conjurer of Spectacle",
        "{2}{G}{W}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::SpellsYouCastHave {
        spells: nonlegendary_creature().nth_among_spells_this_turn(1, nonlegendary_creature()),
        ability: Box::new(Ability::demonstrate()),
    }))
}

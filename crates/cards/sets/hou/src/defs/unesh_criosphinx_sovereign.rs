use crate::helpers::this_or;
use crate::ids::UNESH_CRIOSPHINX_SOVEREIGN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Unesh, Criosphinx Sovereign: Flying
// Sphinx spells you cast cost {2} less to cast.
// Whenever Unesh or another Sphinx you control enters, reveal the top four cards of your library. An opponent separates those cards into two piles. Put one pile into your hand and the other into your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(UNESH_CRIOSPHINX_SOVEREIGN, "Unesh, Criosphinx Sovereign", "{4}{U}{U}", &["Sphinx"], 4, 4).legendary().with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().subtype("Sphinx"),
        amount: 2,
        per: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::enters(this_or(ObjectFilter::permanent().subtype("Sphinx").you_control())),
            vec![],
            Effect::ChosenBy {
                chooser: PlayerRef::EachOpponent,
                effect: Box::new(Effect::separate_piles(CardSource::TopOfLibrary(4), PlayerRef::Controller, CardDestination::Hand, CardDestination::Graveyard)),
            },
        )
        .with_text("Whenever Unesh or another Sphinx you control enters, reveal the top four cards of your library. An opponent separates those cards into two piles. Put one pile into your hand and the other into your graveyard."),
    )
}

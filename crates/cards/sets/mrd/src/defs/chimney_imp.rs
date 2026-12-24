use crate::ids::CHIMNEY_IMP;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CardDestination;
use mtg_engine_core::effect::CardSource;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::RestDestination;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Chimney Imp: Flying
// When this creature dies, target opponent puts a card from their hand on top of their library.
pub fn card() -> CardDefinition {
    let put_back = || Effect::ChooseCards {
        chooser: PlayerRef::Target(0),
        from: CardSource::HandOf(PlayerRef::Target(0)),
        filter: ObjectFilter::card_in_hand(),
        min: 1,
        max: 1,
        destination: CardDestination::TopOfLibrary,
        rest: RestDestination::Stay,
        together: vec![],
    };
    CardDefinition::creature(CHIMNEY_IMP, "Chimney Imp", "{4}{B}", &["Imp"], 1, 2)
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::triggered(Trigger::this_dies(), vec![TargetSpec::opponent()], put_back()).with_text("When this creature dies, target opponent puts a card from their hand on top of their library."))
}

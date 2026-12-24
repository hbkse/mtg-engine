use crate::ids::YOSEI_THE_MORNING_STAR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Yosei, the Morning Star: Flying
// When Yosei dies, target player skips their next untap step. Tap up to five target permanents that player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(YOSEI_THE_MORNING_STAR, "Yosei, the Morning Star", "{4}{W}{W}", &["Dragon", "Spirit"], 5, 5)
.legendary()
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::triggered(Trigger::this_dies(), vec![TargetSpec::player(), TargetSpec::object(ObjectFilter::permanent().controlled_by_target(0)).up_to(Amount::Fixed(5))], Effect::seq(vec![Effect::SkipNextStep { player: PlayerRef::Target(0), step: Step::Untap }, Effect::Tap(Objects::Matching(ObjectFilter::permanent().among_targets()))])).with_text("When Yosei dies, target player skips their next untap step. Tap up to five target permanents that player controls."))
}

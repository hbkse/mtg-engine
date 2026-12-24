use crate::ids::WHIP_VINE;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Whip Vine: Defender; reach (This creature can block creatures with flying.)
// You may choose not to untap this creature during your untap step.
// {T}: Tap target creature with flying blocked by this creature. That creature doesn't untap during its controller's untap step for as long as this creature remains tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WHIP_VINE,"Whip Vine","{2}{G}",&["Plant","Wall"],1,4)
.with_keywords(&[Keyword::Defender, Keyword::Reach])
.with_ability(Ability::Static(StaticAbility::MayChooseNotToUntap))
.with_ability(Ability::activated(vec![Cost::Tap], vec![TargetSpec::object(ObjectFilter::creature().with_keyword(Keyword::Flying).blocked_by(ObjectFilter::attached_self()))], Effect::seq(vec![Effect::Tap(Objects::Target(0)), Effect::doesnt_untap_for_as_long_as(Objects::Target(0), Objects::This, ObjectFilter::permanent().tapped(true))])).with_text("{T}: Tap target creature with flying blocked by this creature. That creature doesn't untap during its controller's untap step for as long as this creature remains tapped."))
}

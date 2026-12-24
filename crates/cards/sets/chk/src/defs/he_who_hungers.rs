use crate::helpers::*;
use crate::ids::HE_WHO_HUNGERS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ControllerFilter;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// He Who Hungers: Flying
// {1}, Sacrifice a Spirit: Target opponent reveals their hand. You choose a card from it. That player discards that card. Activate only as a sorcery.
// Soulshift 4 (When this creature dies, you may return target Spirit card with mana value 4 or less from your graveyard to your hand.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(HE_WHO_HUNGERS, "He Who Hungers", "{4}{B}", &["Spirit"], 3, 2)
.legendary()
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::soulshift(4))
.with_ability(Ability::activated_sorcery(vec![mana("{1}"), Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Spirit").you_control())], vec![TargetSpec::opponent()], Effect::seq(vec![
    Effect::Reveal(Objects::Matching(ObjectFilter::card_in_hand().owned_by(ControllerFilter::TargetPlayer(0)))),
    Effect::choose_objects(PlayerRef::Controller, ObjectFilter::card_in_hand().owned_by(ControllerFilter::TargetPlayer(0)), 1).named("chosen"),
    Effect::DiscardObjects(Objects::named("chosen")),
])).with_text("{1}, Sacrifice a Spirit: Target opponent reveals their hand. You choose a card from it. That player discards that card. Activate only as a sorcery."))
}

use crate::ids::THRILL_OF_THE_HUNT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Thrill of the Hunt: Target creature gets +1/+2 until end of turn.
// Flashback {W} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(THRILL_OF_THE_HUNT, "Thrill of the Hunt", "{G}")
        .spell(vec![TargetSpec::creature()], Effect::pump(0, 1, 2))
        .with_ability(Ability::flashback("{W}"))
}

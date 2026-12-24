use crate::ids::FERVENT_DENIAL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Fervent Denial: Counter target spell.
// Flashback {5}{U}{U} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(FERVENT_DENIAL, "Fervent Denial", "{3}{U}{U}")
        .spell(vec![TargetSpec::spell()], Effect::counter(0))
        .with_ability(Ability::flashback("{5}{U}{U}"))
}

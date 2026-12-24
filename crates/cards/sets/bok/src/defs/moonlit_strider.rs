use crate::ids::MOONLIT_STRIDER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Moonlit Strider: Sacrifice this creature: Target creature you control gains protection from the color of your choice until end of turn.
// Soulshift 3 (When this creature dies, you may return target Spirit card with mana value 3 or less from your graveyard to your hand.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(MOONLIT_STRIDER, "Moonlit Strider", "{3}{W}", &["Spirit"], 1, 4)
.with_ability(Ability::soulshift(3))
.with_ability(Ability::activated(vec![Cost::SacrificeThis], vec![TargetSpec::creature().you_control()], Effect::seq(vec![
                Effect::ChooseColor,
                // Rules 608.2d / 611.2c: the chosen color is fixed into the
                // granted protection (702.16a).
                Effect::gain_ability(
                    Objects::Target(0),
                    Ability::ProtectionFrom(
                        ObjectFilter::in_zone(FilterZone::Any).chosen_color(),
                    ),
                ),
            ])).with_text("Sacrifice this creature: Target creature you control gains protection from the color of your choice until end of turn."))
}

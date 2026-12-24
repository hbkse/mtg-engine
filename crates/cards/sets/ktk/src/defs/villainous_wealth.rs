use crate::ids::VILLAINOUS_WEALTH;

use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Villainous Wealth: Target opponent exiles the top X cards of their library. You may cast any number of spells with mana value X or less from among them without paying their mana costs.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(VILLAINOUS_WEALTH, "Villainous Wealth", "{X}{B}{G}{U}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::exile(Objects::TopOfLibrary {
                of: PlayerRef::Target(0),
                count: Box::new(Amount::X),
            })
            .named("exiled"),
            Effect::cast_any_number(Objects::named("exiled"), true)
                .casting_spells(ObjectFilter::spell().max_mana_value_amount(Amount::X)),
        ]),
    )
}

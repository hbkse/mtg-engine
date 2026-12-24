use crate::helpers::*;
use crate::ids::SUMMONS_OF_SARUMAN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, Together};

// Summons of Saruman: Amass Orcs X. Mill X cards. You may cast an instant or sorcery spell with mana value X or less from among them without paying its mana cost. (To amass Orcs X, put X +1/+1 counters on an Army you control. It's also an Orc. If you don't control an Army, create a 0/0 black Orc Army creature token first.)
// Flashback—{3}{U}{R}, Exile X cards from your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SUMMONS_OF_SARUMAN, "Summons of Saruman", "{X}{U}{R}")
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::amass(PlayerRef::Controller, "Orc", Amount::X),
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::X,
                }
                .named("milled"),
                // Rule 608.2g: cast while this resolves; the mana value is
                // the spell's as proposed (601.2b), not the card's.
                Effect::cast_any_number(Objects::named("milled"), true)
                    .casting_spells(instant_or_sorcery_spell())
                    .cast_up_to(1)
                    .total_mana_value_at_most(Amount::X),
            ]),
        )
        .with_ability(Ability::flashback("{3}{U}{R}"))
        // Rules 107.3a / 601.2b: exactly X of them, X announced as it's cast.
        .with_ability(Ability::FlashbackAdditionalCost(Cost::ExileAnyNumber {
            filter: ObjectFilter::card_in_graveyard().you_own(),
            together: vec![Together::AtLeast(Amount::X), Together::AtMost(Amount::X)],
        }))
}

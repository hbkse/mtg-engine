use crate::helpers::*;
use crate::ids::DOMINATING_VAMPIRE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Dominating Vampire: When this creature enters, gain control of target creature with mana value less than or equal to the number of Vampires you control until end of turn. Untap that creature. It gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DOMINATING_VAMPIRE, "Dominating Vampire", "{1}{R}{R}", &["Vampire"], 3, 3)
    .with_ability(Ability::triggered(
        Trigger::this_enters(),
        vec![TargetSpec::object(ObjectFilter::creature().max_mana_value_amount(count(ObjectFilter::permanent().you_control().subtype("Vampire"))))],
        Effect::seq(vec![
            Effect::GainControl {
                what: Objects::Target(0),
                player: PlayerRef::Controller,
                until_end_of_turn: true,
            },
            Effect::Untap(Objects::Target(0)),
            Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
        ]),
    )
    .with_text("When this creature enters, gain control of target creature with mana value less than or equal to the number of Vampires you control until end of turn. Untap that creature. It gains haste until end of turn."))
}

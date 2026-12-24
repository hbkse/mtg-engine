use crate::helpers::*;
use crate::ids::CHAOS_HARLEQUIN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Chaos Harlequin: {R}: Exile the top card of your library. If that card is a land card, this creature gets -4/-0 until end of turn. Otherwise, this creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CHAOS_HARLEQUIN,"Chaos Harlequin","{2}{R}{R}",&["Human"],2,4)
.with_ability(Ability::activated(vec![mana("{R}")], vec![], Effect::seq(vec![Effect::exile(Objects::TopOfLibrary { of: PlayerRef::Controller, count: Box::new(Amount::Fixed(1)) }).named("exiled"), Effect::if_else(Condition::Matches { what: Objects::named("exiled"), filter: ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Land) }, Effect::pump_self(-4, 0), Effect::pump_self(2, 0))])).with_text("{R}: Exile the top card of your library. If that card is a land card, this creature gets -4/-0 until end of turn. Otherwise, this creature gets +2/+0 until end of turn."))
}

use crate::helpers::*;
use crate::ids::MACABRE_MOCKERY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
// Macabre Mockery: Put target creature card from an opponent's graveyard onto the battlefield under your control. It gets +2/+0 and gains haste until end of turn. Sacrifice it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MACABRE_MOCKERY, "Macabre Mockery", "{2}{B}{R}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard()
                .with_type(CardType::Creature)
                .owned_by(ControllerFilter::Opponent),
        )],
        Effect::seq(vec![
            Effect::put_onto_battlefield(Objects::Target(0)).named("entered"),
            Effect::Pump {
                what: Objects::named("entered"),
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(0),
            },
            Effect::gain_keyword(Objects::named("entered"), Keyword::Haste),
            at_next_end_step(Effect::sacrifice(Objects::named("entered"))),
        ]),
    )
}

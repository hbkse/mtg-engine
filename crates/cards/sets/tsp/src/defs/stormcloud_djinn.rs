use crate::helpers::*;
use crate::ids::STORMCLOUD_DJINN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Stormcloud Djinn: Flying
// This creature can block only creatures with flying.
// {R}{R}: This creature gets +2/+0 until end of turn and deals 1 damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STORMCLOUD_DJINN,
        "Stormcloud Djinn",
        "{4}{U}",
        &["Djinn"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::can_block_only(
            ObjectFilter::creature().with_keyword(Keyword::Flying),
        ),
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{R}{R}")],
            vec![],
            Effect::seq(vec![
                Effect::Pump {
                    what: Objects::This,
                    power: Amount::Fixed(2),
                    toughness: Amount::Fixed(0),
                },
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::Controller),
                    amount: Amount::Fixed(1),
                },
            ]),
        )
        .with_text("{R}{R}: This creature gets +2/+0 until end of turn and deals 1 damage to you."),
    )
}

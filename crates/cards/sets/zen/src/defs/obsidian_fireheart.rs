use crate::helpers::*;
use crate::ids::OBSIDIAN_FIREHEART;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Obsidian Fireheart: {1}{R}{R}: Put a blaze counter on target land without a blaze counter on it. For as long as that land has a blaze counter on it, it has "At the beginning of your upkeep, this land deals 1 damage to you." (The land continues to burn after this creature has left the battlefield.)
pub fn card() -> CardDefinition {
    let blaze = || CounterKind::Named("blaze".into());
    CardDefinition::creature(OBSIDIAN_FIREHEART, "Obsidian Fireheart", "{1}{R}{R}{R}", &["Elemental"], 4, 4).with_ability(
        Ability::activated(
            vec![mana("{1}{R}{R}")],
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .with(Predicate::Not(Box::new(Predicate::Counter(blaze())))),
            )],
            Effect::seq(vec![
                put_counters(Objects::Target(0), blaze(), 1),
                // Rule 611.2b: for as long as it has a blaze counter.
                Effect::ForAsLongAs {
                    condition: ForAsLongAs::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::permanent().with_counter(blaze()),
                    },
                    effect: Box::new(Effect::gain_ability(
                        Objects::Target(0),
                        Ability::triggered(
                            Trigger::your_upkeep(),
                            vec![],
                            Effect::DealDamage {
                                from: Objects::This,
                                to: DamageTo::Players(PlayerRef::Controller),
                                amount: Amount::Fixed(1),
                            },
                        )
                        .with_text("At the beginning of your upkeep, this land deals 1 damage to you."),
                    )),
                },
            ]),
        )
        .with_text("{1}{R}{R}: Put a blaze counter on target land without a blaze counter on it. For as long as that land has a blaze counter on it, it has \"At the beginning of your upkeep, this land deals 1 damage to you.\" (The land continues to burn after this creature has left the battlefield.)"),
    )
}

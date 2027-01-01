//! Mana produced, doubled and lost.

use super::super::Progress;
use super::super::context::{amount, matching, object_ids, players};
use super::log_mana;
use crate::effect::{Amount, Effect, ManaProduce, Objects};
use crate::engine::asker::Asker;
use crate::i18n::msg;
use crate::mana::{ManaSymbol, ManaType, ManaUnit};
use crate::state::{EffectChoice, GameState, ResolutionContext};

/// Follows one of the instructions `super::step` sends here.
pub(super) fn follow(s: &mut GameState, effect: &Effect, ctx: &mut ResolutionContext) -> Progress {
    match effect {
        Effect::ProduceMana {
            mana,
            restriction,
            rider,
            persistent,
        } => {
            // Rules 608.2d / 106.1a: "add N mana in any combination of
            // colors" from a resolving spell or ability (not a mana ability,
            // whose colors came with its activation): the player adding it
            // chooses the color of each mana, one at a time.
            if let ManaProduce::AnyCombination {
                count,
                options,
                colors_of,
            } = mana
                && ctx.mana_combination.is_empty()
                && !ctx.immediate
            {
                // Rules 105.1 / 106.1a: "of its colors", fixed now for every
                // mana of it; 106.5: no color, no mana.
                let options = &s.combination_types(options, colors_of.as_ref(), Asker::of(ctx));
                let n = amount(s, ctx, count).max(0);
                if n == 0 || options.is_empty() {
                    return Progress::Continue;
                }
                let then = options
                    .iter()
                    .map(|m| {
                        let one = |mana| Effect::ProduceMana {
                            mana,
                            restriction: restriction.clone(),
                            rider: rider.clone(),
                            persistent: *persistent,
                        };
                        Effect::seq(vec![
                            one(ManaProduce::Fixed(vec![*m])),
                            one(ManaProduce::AnyCombination {
                                count: Amount::Fixed(n - 1),
                                options: options.clone(),
                                colors_of: None,
                            }),
                        ])
                    })
                    .collect();
                return Progress::Pause {
                    player: ctx.that_player.unwrap_or(ctx.controller),
                    choice: EffectChoice::HybridMana {
                        options: options.clone(),
                        then,
                    },
                };
            }
            // Rule 106.1a: "two mana of any one color and two mana of any
            // other color": the first type now, then the next among the
            // others.
            if let ManaProduce::DifferentColors { options, counts } = mana
                && ctx.mana_combination.is_empty()
            {
                let Some((first, rest)) = counts.split_first() else {
                    return Progress::Continue;
                };
                let then = options
                    .iter()
                    .map(|m| {
                        Effect::seq(vec![
                            Effect::ProduceMana {
                                mana: ManaProduce::Fixed(vec![*m; *first as usize]),
                                restriction: restriction.clone(),
                                rider: rider.clone(),
                                persistent: *persistent,
                            },
                            Effect::ProduceMana {
                                mana: ManaProduce::DifferentColors {
                                    options: options.iter().copied().filter(|o| o != m).collect(),
                                    counts: rest.to_vec(),
                                },
                                restriction: restriction.clone(),
                                rider: rider.clone(),
                                persistent: *persistent,
                            },
                        ])
                    })
                    .collect();
                return Progress::Pause {
                    player: ctx.that_player.unwrap_or(ctx.controller),
                    choice: EffectChoice::HybridMana {
                        options: options.clone(),
                        then,
                    },
                };
            }
            // Rules 608.2d / 106.1a: "add one mana of any color" from a
            // resolving spell or ability (not a mana ability, whose choice
            // came with its activation): its controller chooses the type
            // now.
            if ctx.mana_choice.is_none()
                && !ctx.immediate
                && let ManaProduce::Choice { options, .. }
                | ManaProduce::ChoiceCounted { options, .. } = mana
                && options.len() > 1
            {
                // Rule 608.2h: each option's amount computed as if chosen
                // ("equal to your devotion to that color").
                let n = |m: crate::mana::ManaType| match mana {
                    ManaProduce::Choice { count, .. } => *count as usize,
                    ManaProduce::ChoiceCounted { count, .. } => {
                        let mut chosen = ctx.clone();
                        chosen.mana_choice = Some(m);
                        amount(s, &chosen, count).max(0) as usize
                    }
                    _ => 0,
                };
                let then = options
                    .iter()
                    .map(|m| Effect::ProduceMana {
                        mana: ManaProduce::Fixed(vec![*m; n(*m)]),
                        restriction: restriction.clone(),
                        rider: rider.clone(),
                        persistent: *persistent,
                    })
                    .collect();
                return Progress::Pause {
                    player: ctx.that_player.unwrap_or(ctx.controller),
                    choice: EffectChoice::HybridMana {
                        options: options.clone(),
                        then,
                    },
                };
            }
            // Rules 106.8-106.10: mana represented by symbols; a hybrid
            // symbol waits for its half to be chosen.
            let mut hybrid: Option<(ManaType, ManaType, Vec<ManaSymbol>)> = None;
            let symbol_mana =
                |symbols: &[ManaSymbol],
                 hybrid: &mut Option<(ManaType, ManaType, Vec<ManaSymbol>)>| {
                    let mut kinds = vec![];
                    for (i, sym) in symbols.iter().enumerate() {
                        match *sym {
                            ManaSymbol::Colored(c) | ManaSymbol::Phyrexian(c) => {
                                kinds.push(ManaType::from_color(c))
                            }
                            ManaSymbol::Colorless => kinds.push(ManaType::Colorless),
                            // Rule 106.11: {S} added is colorless mana.
                            ManaSymbol::Snow => kinds.push(ManaType::Colorless),
                            // Only in costs paid under 609.4b; as its color.
                            ManaSymbol::Generic(n) => {
                                kinds.extend(std::iter::repeat_n(ManaType::Colorless, n as usize))
                            }
                            ManaSymbol::X | ManaSymbol::OfX(_) => {}
                            // Rules 106.8-106.9: a hybrid Phyrexian symbol
                            // adds one mana of the half chosen.
                            ManaSymbol::Hybrid(a, b) | ManaSymbol::HybridPhyrexian(a, b) => {
                                *hybrid = Some((
                                    ManaType::from_color(a),
                                    ManaType::from_color(b),
                                    symbols[i + 1..].to_vec(),
                                ));
                                break;
                            }
                            // Rule 106.8: a monocolored hybrid symbol's
                            // halves are its color and two colorless.
                            ManaSymbol::MonoHybrid(c) | ManaSymbol::ColorlessHybrid(c) => {
                                *hybrid = Some((
                                    ManaType::from_color(c),
                                    ManaType::Colorless,
                                    symbols[i + 1..].to_vec(),
                                ));
                                break;
                            }
                        }
                    }
                    kinds
                };
            let kinds: Vec<ManaType> = match mana {
                ManaProduce::ManaCostOf(what) => {
                    let symbols: Vec<ManaSymbol> = object_ids(s, ctx, what)
                        .first()
                        .and_then(|id| s.characteristics_arc(*id))
                        .and_then(|c| c.mana_cost.clone())
                        .map(|c| c.symbols)
                        .unwrap_or_default();
                    symbol_mana(&symbols, &mut hybrid)
                }
                ManaProduce::ColoredSymbolsOf(what) => {
                    let symbols: Vec<ManaSymbol> = object_ids(s, ctx, what)
                        .iter()
                        .filter_map(|id| s.characteristics_arc(*id))
                        .filter_map(|c| c.mana_cost.clone())
                        .flat_map(|c| c.symbols)
                        .filter_map(|symbol| match symbol {
                            // Rule 107.4e: {2/W} is a white mana symbol.
                            ManaSymbol::MonoHybrid(c) | ManaSymbol::ColorlessHybrid(c) => {
                                Some(ManaSymbol::Colored(c))
                            }
                            ManaSymbol::Colored(_)
                            | ManaSymbol::Phyrexian(_)
                            | ManaSymbol::Hybrid(..)
                            | ManaSymbol::HybridPhyrexian(..) => Some(symbol),
                            ManaSymbol::Colorless
                            | ManaSymbol::Snow
                            | ManaSymbol::Generic(_)
                            | ManaSymbol::X
                            | ManaSymbol::OfX(_) => None,
                        })
                        .collect();
                    symbol_mana(&symbols, &mut hybrid)
                }
                ManaProduce::Symbols(symbols) => symbol_mana(symbols, &mut hybrid),
                // Rule 106.1a: the colors chosen as it was activated.
                ManaProduce::AnyCombination { count, .. }
                | ManaProduce::AnyOfTypesProduced { count } => {
                    let n = amount(s, ctx, count).max(0) as usize;
                    ctx.mana_combination.iter().copied().take(n).collect()
                }
                // Rules 105.1 / 106.1a: one mana of each color among them.
                ManaProduce::EachColorAmong(filter) => {
                    let mut colors: Vec<crate::mana::Color> = matching(s, ctx, filter)
                        .into_iter()
                        .filter_map(|id| s.characteristics_arc(id))
                        .flat_map(|c| c.colors.clone())
                        .collect();
                    colors.sort();
                    colors.dedup();
                    colors.into_iter().map(ManaType::from_color).collect()
                }
                ManaProduce::Fixed(kinds) => kinds.clone(),
                // Rule 903.4f: no commander, no color identity: no mana.
                ManaProduce::CommanderColorIdentity => vec![],
                // Named as it was activated (else chosen above).
                ManaProduce::DifferentColors { .. } => ctx.mana_combination.clone(),
                ManaProduce::Choice { options, count } => {
                    // The choice was validated when the ability was activated.
                    let chosen = ctx
                        .mana_choice
                        .filter(|m| options.contains(m))
                        .unwrap_or(options[0]);
                    vec![chosen; *count as usize]
                }
                // "Of the chosen color": chosen as this resolves (608.2d),
                // else as the source entered (614.12a); no choice, no mana.
                ManaProduce::ChosenColor { count } => {
                    let n = amount(s, ctx, count).max(0) as usize;
                    ctx.chosen_color
                        .or_else(|| s.last_known_object(ctx.source).and_then(|o| o.chosen_color))
                        .map(|c| vec![ManaType::from_color(c); n])
                        .unwrap_or_default()
                }
                // Rule 607.2d: chosen as it was activated.
                ManaProduce::ChoiceOrChosenColor { options } => {
                    let options = crate::state::or_chosen_color(
                        options,
                        s.last_known_object(ctx.source).and_then(|o| o.chosen_color),
                    );
                    ctx.mana_choice
                        .filter(|m| options.contains(m))
                        .or(options.first().copied())
                        .into_iter()
                        .collect()
                }
                // Rule 207.5: chosen as it was activated.
                ManaProduce::CircledColors => {
                    let options = s.circled_mana(ctx.source);
                    ctx.mana_choice
                        .filter(|m| options.contains(m))
                        .or(options.first().copied())
                        .into_iter()
                        .collect()
                }
                // Rule 607.2e: the type its linked ability noted; none, no mana.
                ManaProduce::NotedType => s
                    .last_known_object(ctx.source)
                    .and_then(|o| o.noted_mana)
                    .into_iter()
                    .collect(),
                ManaProduce::NotedTypeAndAmount => s
                    .last_known_object(ctx.source)
                    .map(|o| o.noted_amount.clone())
                    .unwrap_or_default(),
                ManaProduce::ChoiceCounted { options, count } => {
                    let n = amount(s, ctx, count).max(0) as usize;
                    let chosen = ctx
                        .mana_choice
                        .filter(|m| options.contains(m))
                        .unwrap_or(options[0]);
                    vec![chosen; n]
                }
                // "Add {G} for each Elf you control".
                ManaProduce::Per { mana, filter } => {
                    vec![*mana; matching(s, ctx, filter).len()]
                }
                // Rule 106.7: one mana of a type the permanents could
                // produce, chosen on activation; 106.5: if no type can be
                // defined this way, no mana.
                // Rule 106.12a: a type the triggering mana ability produced
                // (the land's controller chose among several as they
                // activated it, `ManaSource::mana_choice`).
                ManaProduce::OneOfTypesProduced => {
                    let mut options = ctx.mana_produced.clone();
                    options.sort();
                    options.dedup();
                    ctx.mana_choice
                        .filter(|m| options.contains(m))
                        .or(options.first().copied())
                        .into_iter()
                        .collect()
                }
                ManaProduce::CouldProduce { of, count, .. } => {
                    let named = match of {
                        Objects::Matching(_) => vec![],
                        of => object_ids(s, ctx, of),
                    };
                    let options = s.could_produce_by(ctx.controller, ctx.source, mana, &named);
                    let n = amount(s, ctx, count).max(0) as usize;
                    ctx.mana_choice
                        .filter(|m| options.contains(m))
                        .or(options.first().copied())
                        .map(|m| vec![m; n])
                        .unwrap_or_default()
                }
            };
            let kinds = replaced_mana(s, ctx, kinds);
            ctx.mana_produced.extend(kinds.iter().copied());
            // Rule 106.6: the restriction is fixed as the mana is produced.
            let mut restriction = restriction.as_ref().map(|r| ctx.capture(s, r));
            if ctx.tapped_for_mana
                && crate::engine::casting::tapped_mana_is_for_spells(s, ctx.controller, ctx.source)
            {
                restriction = Some(crate::mana::ManaRestriction::for_spells_only(restriction));
            }
            // "Each player adds ..." (`ForEachPlayer`) or "its controller
            // adds" (a player the ability refers to) adds to that player's
            // pool; otherwise the controller's.
            let to = ctx.that_player.unwrap_or(ctx.controller);
            // Rules 106.3 / 107.4h / 205.4g: from a snow source (the spell,
            // or the ability's source as it is or last existed).
            let snow = s
                .characteristics_arc(ctx.source)
                .or_else(|| s.last_known_object(ctx.source).map(|o| o.card.clone()))
                .is_some_and(|c| c.supertypes.contains(&crate::card::Supertype::Snow));
            for kind in kinds {
                s.player_mut(to).mana_pool.add_unit(ManaUnit {
                    kind,
                    restriction: restriction.clone(),
                    rider: rider.clone(),
                    persistent: *persistent,
                    // Rule 106.3: the source of mana is the spell or the
                    // ability's source that produced it.
                    source: Some(ctx.source),
                    until_end_of_combat: false,
                    snow,
                });
            }
            log_mana(s, to);
            if let Some((a, b, rest)) = hybrid {
                // Rule 106.8: the player chooses one half of the symbol.
                let then = [a, b]
                    .iter()
                    .map(|kind| {
                        let half = match kind.color() {
                            Some(color) => ManaSymbol::Colored(color),
                            None => ManaSymbol::Generic(2),
                        };
                        let mut symbols = vec![half];
                        symbols.extend(rest.iter().cloned());
                        Effect::ProduceMana {
                            mana: ManaProduce::Symbols(symbols),
                            restriction: restriction.clone(),
                            rider: rider.clone(),
                            persistent: *persistent,
                        }
                    })
                    .collect();
                return Progress::Pause {
                    player: to,
                    choice: EffectChoice::HybridMana {
                        options: vec![a, b],
                        then,
                    },
                };
            }
        }
        Effect::LoseUnspentMana(who) => {
            let mut lost = vec![];
            for p in players(s, ctx, *who) {
                lost.extend(crate::mechanics::firebending::lose_unspent_mana(
                    s, p, false,
                ));
            }
            ctx.last_count = Some(lost.len() as i32);
            ctx.mana_lost = lost;
        }
        // Rule 106.13: the mana itself, its sources, restrictions and
        // additional effects unchanged; only what replaces the adding of
        // mana (614.1a) changes its type or how much there is.
        Effect::AddManaLostThisWay => {
            let to = ctx.that_player.unwrap_or(ctx.controller);
            let lost = std::mem::take(&mut ctx.mana_lost);
            let kinds = replaced_mana(s, ctx, lost.iter().map(|u| u.kind).collect());
            for (unit, kind) in lost.iter().cycle().zip(kinds) {
                s.player_mut(to).mana_pool.add_unit(ManaUnit {
                    kind,
                    ..unit.clone()
                });
            }
            log_mana(s, to);
        }
        // Rules 605.3 / 608.2d: one permanent at a time, in the order the
        // player chooses.
        Effect::ActivateManaAbilityOfEach { player, what } => {
            let Some(p) = players(s, ctx, *player).first().copied() else {
                return Progress::Continue;
            };
            let permanents = matching(s, ctx, what)
                .into_iter()
                .filter(|id| {
                    s.object(*id)
                        .is_some_and(|o| o.is_on_battlefield() && o.controller == p)
                })
                .collect();
            if let Some(choice) = super::super::mana_of_each::ask(s, p, permanents) {
                return Progress::Pause { player: p, choice };
            }
        }
        Effect::DoubleMana => {
            // Rule 701.10f: add as much of each type as there already is.
            let pool = &s.player(ctx.controller).mana_pool;
            let counts: Vec<(ManaType, u32)> = ManaType::ALL
                .iter()
                .map(|t| (*t, pool.get(*t)))
                .filter(|(_, n)| *n > 0)
                .collect();
            let added = counts
                .into_iter()
                .flat_map(|(t, n)| vec![t; n as usize])
                .collect();
            for t in replaced_mana(s, ctx, added) {
                s.player_mut(ctx.controller).mana_pool.add(t, 1);
            }
            log_mana(s, ctx.controller);
        }
        other => unreachable!("`super::step` sent {other:?} here"),
    }
    Progress::Continue
}

/// Rules 106.12b / 614.1a: the mana the resolving spell or ability adds
/// instead of `kinds`: "if you tap a permanent for mana, it produces twice
/// (three times) as much of that mana instead" (a mana ability with {T} in
/// its cost), "spells and abilities you control that would add colored mana
/// instead add that much white mana".
fn replaced_mana(
    s: &mut GameState,
    ctx: &ResolutionContext,
    mut kinds: Vec<ManaType>,
) -> Vec<ManaType> {
    let (source, player, tapped) = (ctx.source, ctx.controller, ctx.tapped_for_mana);
    let choice = ctx.replaced_mana_choice;
    crate::engine::replacement::apply_all(
        s,
        &mut kinds,
        player,
        crate::target::Target::Object(source),
        |s, _| {
            if tapped {
                msg!(
                    "replacement-event-tapped-for-mana",
                    card = s.name_arg(source)
                )
            } else {
                msg!("replacement-event-adds-mana", card = s.name_arg(source))
            }
        },
        |s, kinds| {
            crate::engine::replacement::mana_replacements(s, source, player, tapped)
                .into_iter()
                .filter(|r| !kinds.is_empty() && r.change.applies_to(kinds))
                .map(|r| {
                    crate::engine::replacement::Applicable::of_static(r.source, r.index, r.change)
                })
                .collect()
        },
        |_, kinds, change| *kinds = change.apply(std::mem::take(kinds), choice),
    );
    kinds
}
